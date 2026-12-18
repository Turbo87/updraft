import type * as GeoJSON from 'geojson';
import type { ErrorEvent, GeoJSONSource, GeoJSONSourceDiff, Subscription } from 'maplibre-gl';

type UpdatableSource = Pick<GeoJSONSource, 'setData' | 'updateData'> & {
  on(type: 'error', listener: (event: ErrorEvent) => void): Subscription;
};

/**
 * Sends the changes of one GeoJSON source to MapLibre.
 *
 * At most one source update starts in each frame, and only after the previous
 * update is complete. The changes that arrive before that become one update.
 * The source can thus not fall behind without a limit when the changes arrive
 * faster than MapLibre applies them.
 *
 * A failed update causes a rebuild of the source. A failed rebuild waits for
 * the next change and then runs again. Both failures log a warning.
 */
export class SourceUpdates {
  #source: UpdatableSource;
  #name: string;
  #currentData: () => GeoJSON.FeatureCollection;
  /** A rebuild reads the current data when it starts, so it needs no diffs. */
  #waiting: MergedDiff | 'rebuild' | null = null;
  #frame: number | null = null;
  #running = false;
  #stopped = false;

  /** `name` identifies the source in warnings. `currentData` returns the complete source data. */
  constructor(source: UpdatableSource, name: string, currentData: () => GeoJSON.FeatureCollection) {
    this.#source = source;
    this.#name = name;
    this.#currentData = currentData;
  }

  /** Each added feature must have an `id`. The `update` list of the diff is not supported. */
  update(diff: GeoJSONSourceDiff): void {
    this.#waiting ??= new MergedDiff();
    if (this.#waiting !== 'rebuild') this.#waiting.merge(diff);
    this.#schedule();
  }

  /** Replaces the source data with the current data. */
  rebuild(): void {
    this.#waiting = 'rebuild';
    this.#schedule();
  }

  /** Discards the waiting changes. An update that already runs continues. */
  stop(): void {
    this.#stopped = true;
    if (this.#frame !== null) cancelAnimationFrame(this.#frame);
  }

  #schedule(): void {
    if (this.#stopped || this.#running) return;
    this.#frame ??= requestAnimationFrame(() => void this.#send());
  }

  async #send(): Promise<void> {
    let change = this.#waiting;
    this.#waiting = null;
    this.#frame = null;
    if (!change) return;

    this.#running = true;
    let error = await this.#apply(change);
    this.#running = false;

    if (error) {
      let rebuildFailed = change === 'rebuild';
      let message = rebuildFailed ? 'rebuild failed.' : 'update failed. Rebuilding the source.';
      console.warn(`${this.#name} source ${message}`, error);
      this.#waiting = 'rebuild';
      if (rebuildFailed) return;
    }
    if (this.#waiting) this.#schedule();
  }

  /** Returns the error of a failed update. MapLibre resolves its promise and fires an event. */
  async #apply(change: MergedDiff | 'rebuild'): Promise<unknown> {
    let error: unknown;
    let subscription = this.#source.on('error', (event) => {
      error ??= event.error;
    });

    try {
      if (change === 'rebuild') await this.#source.setData(this.#currentData());
      else await this.#source.updateData(change.diff());
    } catch (thrown) {
      error ??= thrown;
    } finally {
      subscription.unsubscribe();
    }
    return error;
  }
}

type FeatureId = string | number | undefined;

/** One diff that has the same result as the merged diffs in sequence. */
class MergedDiff {
  #removeAll = false;
  #removed = new Set<string | number>();
  #added = new Map<FeatureId, GeoJSON.Feature>();

  merge({ removeAll, remove = [], add = [] }: GeoJSONSourceDiff): void {
    if (removeAll) {
      this.#removeAll = true;
      this.#removed.clear();
      this.#added.clear();
    }
    for (let id of remove) {
      this.#removed.add(id);
      this.#added.delete(id);
    }
    for (let feature of add) this.#added.set(feature.id, feature);
  }

  /** MapLibre removes features before it adds features, so an ID can be in both lists. */
  diff(): GeoJSONSourceDiff {
    return {
      ...(this.#removeAll && { removeAll: true }),
      ...(this.#removed.size > 0 && { remove: [...this.#removed] }),
      ...(this.#added.size > 0 && { add: [...this.#added.values()] }),
    };
  }
}
