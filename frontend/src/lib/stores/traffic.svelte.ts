import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';

import { SvelteMap } from 'svelte/reactivity';

import { TrafficTrails } from '#lib/map/traffic-trail.js';

export type TrafficSubscriber = (
  update: TrafficUpdate,
  currentTargets: ReadonlyMap<string, PublishedTrafficTarget>,
) => void;

export class TrafficStore {
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Subscriptions do not affect rendering.
  #subscribers = new Set<TrafficSubscriber>();

  #replayClock: number | null = null;

  /** The number of calls of `clearHistory()`. */
  #clearCount = $state(0);

  /** The time on the clock of `now()` and the clear count when the page received each target. */
  #received = new WeakMap<PublishedTrafficTarget, { at: number; clearCount: number }>();

  current = new SvelteMap<string, PublishedTrafficTarget>();
  initialized = $state(false);
  trails = new TrafficTrails();

  /**
   * The time for the fade of the trails and the age of the positions, in milliseconds. A replay
   * uses its clock, so both follow its speed and stop during a pause. The clock can be up to 1 s
   * behind the traffic.
   */
  now(): number {
    return this.#replayClock ?? performance.now();
  }

  /**
   * The age of the position of `target` at the time `now` on the clock of `now()`, or `null` for a
   * target from before a seek. The target must come from this store, but it can be an earlier state or
   * a removed target.
   */
  positionAgeSeconds(target: PublishedTrafficTarget, now: number): number | null {
    if (this.isFromBeforeSeek(target)) return null;
    let receivedAt = this.#received.get(target)?.at ?? now;
    return target.positionAgeSeconds + Math.max(0, now - receivedAt) / 1000;
  }

  /**
   * Whether the page received `target` before the last seek in a replay. Its position, altitude, and
   * movement then belong to another time. Only values that do not change during a flight are still
   * correct, such as the names. The target must come from this store.
   */
  isFromBeforeSeek(target: PublishedTrafficTarget): boolean {
    let received = this.#received.get(target);
    return received !== undefined && received.clearCount !== this.#clearCount;
  }

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.#replayClock = topic.value?.unixMilliseconds ?? null;
    if (topic.topic === 'instruments') this.#receiveOwnship(topic.value.gps);
    if (topic.topic !== 'traffic') return;

    if (topic.value.type === 'snapshot') {
      this.current.clear();
      for (let target of topic.value.value) {
        this.#receive(target);
      }
    } else {
      for (let target of topic.value.value.upserts) {
        this.#receive(target);
      }

      for (let id of topic.value.value.removed) {
        this.current.delete(id);
      }
    }

    this.trails.apply(topic.value, this.now());
    this.initialized = true;

    for (let subscriber of this.#subscribers) {
      subscriber(topic.value, this.current);
    }
  }

  #receive(target: PublishedTrafficTarget): void {
    this.current.set(target.id, target);
    this.#received.set(target, { at: this.now(), clearCount: this.#clearCount });
  }

  #receiveOwnship(gps: GpsInstruments | null): void {
    if (!gps || gps.stale || gps.altitudeMeters === null) return;
    this.trails.applyOwnship(gps.altitudeMeters, this.now());
  }

  /**
   * Removes the trails and all altitudes when the page shows another mode or after a seek. The target
   * can be the same as before, but its clock is different. Call it before `apply()` gets the topics of
   * the new time, because all targets that the store already has count as from before the seek.
   */
  clearHistory(): void {
    this.trails = new TrafficTrails();
    this.#clearCount++;
  }

  subscribe(subscriber: TrafficSubscriber): () => void {
    this.#subscribers.add(subscriber);

    return () => {
      this.#subscribers.delete(subscriber);
    };
  }
}
