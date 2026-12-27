import type { UpdraftClient, WeglideFlightTrack, WeglideGlider } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';
import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

import { untrack } from 'svelte';

import { FlightTrack } from '#lib/map/flight-track.svelte.js';

const REFRESH_INTERVAL_MILLISECONDS = 60_000;
/** A record needs up to 0.4 MB of mobile data. */
const TRACK_RELOAD_MILLISECONDS = 5 * 60_000;

type Inputs = {
  client: () => UpdraftClient;
  traffic: () => TrafficStore;
  /** The radio ID of the open target, or `null` while Updraft must not ask WeGlide about it. */
  radioId: () => RadioId | null;
  /** The last known position of the open target, or `undefined` while it is not available. */
  position: () => LatLon | undefined;
};

/**
 * The flight of today, the flight track, and the pilot of the open target from WeGlide.
 *
 * It loads the data when the position is known, and again each minute. The data stays when WeGlide
 * does not answer anymore, because the pilot does not need to know this. The traffic reports continue
 * the flight track. WeGlide can get positions late, so the track also loads again after 5 minutes. It
 * goes away when WeGlide has no positions of today anymore. A track from the shell shows at once, also
 * while a new one loads.
 *
 * Create the instance during component initialization.
 */
export class WeglideData {
  #glider = $state.raw<WeglideGlider | null>(null);
  #picture = $state.raw<{ path: string; url: string } | null>(null);
  #loadedTrack = $state.raw<FlightTrack | null>(null);
  #storedTrackShown = $state(false);
  #loading = $state(false);

  /** Before the first answer about the takeoff, only a stored track and its replacement show. */
  #trackVisible = $derived(
    this.#glider?.flight !== null && (!this.#loading || this.#storedTrackShown),
  );
  /**
   * The positions of today. `null` while they are not available, and for a glider without a takeoff,
   * which has only positions on the ground. A glider that WeGlide does not find in the area can have
   * a track.
   *
   * A stored track does not wait for the answer about the takeoff, because this can need 10 seconds
   * with a bad network. It can thus show positions on the ground until the answer arrives.
   *
   * The track stays the same object when it loads again. A refresh of the other data does not notify
   * the readers.
   */
  readonly flightTrack = $derived(this.#trackVisible ? this.#loadedTrack : null);

  constructor({ client, traffic, radioId, position }: Inputs) {
    // The effect must not run again for each new position.
    let currentRadioId = $derived(radioId());
    let positionKnown = $derived(position() !== undefined);

    $effect.pre(() => {
      let id = currentRadioId;
      this.#glider = null;
      this.#picture = null;
      this.#loadedTrack = null;
      this.#storedTrackShown = false;
      this.#loading = id !== null;
      if (!id || !positionKnown) return;

      let active = true;
      let load = async () => {
        // The shell logs a failure.
        let glider = await client()
          .loadWeglideGlider(id, position()!)
          .catch(() => null);
        if (!active) return;
        this.#loading = false;
        if (!glider) return;
        this.#glider = glider;

        let path = glider.pilot?.picture;
        if (!path || path === this.#picture?.path) return;
        let url = await client()
          .loadWeglidePicture(path)
          .catch(() => null);
        if (active && url) this.#picture = { path, url };
      };
      let store = traffic();
      let continueTrack = () => this.#loadedTrack?.extend(store.trails.positions(id));
      let showTrack = (track: WeglideFlightTrack) => {
        let coreTime = store.trails.coreTime(store.now());
        if (this.#loadedTrack) this.#loadedTrack.reload(track, coreTime);
        else this.#loadedTrack = new FlightTrack(track, coreTime);
        continueTrack();
      };
      let trackLoadedAt = -Infinity;
      let loadTrack = async () => {
        if (performance.now() - trackLoadedAt < TRACK_RELOAD_MILLISECONDS) return;
        let track = await client()
          .loadWeglideFlightTrack(id)
          .catch(() => undefined);
        if (!active || track === undefined) return;
        if (!track) {
          this.#loadedTrack = null;
          return;
        }
        trackLoadedAt = performance.now();
        showTrack(track);
      };
      let openTrack = async () => {
        let stored = await client()
          .storedWeglideFlightTrack(id)
          .catch(() => null);
        if (!active) return;
        if (stored) {
          let { ageMilliseconds } = stored;
          // The real age is not known after the clock of the device went back.
          if (ageMilliseconds >= 0) trackLoadedAt = performance.now() - ageMilliseconds;
          this.#storedTrackShown = true;
          showTrack(stored.track);
        }
        await loadTrack();
      };
      untrack(() => void Promise.all([load(), openTrack()]));
      let refresh = () => void Promise.all([load(), loadTrack()]);
      let timer = setInterval(refresh, REFRESH_INTERVAL_MILLISECONDS);
      let unsubscribe = store.subscribe((update) => {
        if (contains(update, id)) continueTrack();
      });
      return () => {
        active = false;
        clearInterval(timer);
        unsubscribe();
      };
    });
  }

  /** `null` while WeGlide has not returned the glider. */
  get glider(): WeglideGlider | null {
    return this.#glider;
  }

  /** The profile picture of the pilot as a data URL, or `null` while it is not available. */
  get picture(): string | null {
    let isCurrent = this.#picture?.path === this.#glider?.pilot?.picture;
    return isCurrent ? (this.#picture?.url ?? null) : null;
  }

  /** Whether the first answer about the open target is missing. */
  get loading(): boolean {
    return this.#loading;
  }
}

function contains(update: TrafficUpdate, id: string): boolean {
  let targets = update.type === 'snapshot' ? update.value : update.value.upserts;
  return targets.some((target) => target.id === id);
}
