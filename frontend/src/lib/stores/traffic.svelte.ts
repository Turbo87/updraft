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

  /** The time on the clock of `now()` at which the page received each target. */
  #receivedAt = new WeakMap<PublishedTrafficTarget, number>();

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
   * The age of the position of `target` at the time `now` on the clock of `now()`. The target must
   * come from this store, but it can be an earlier state or a removed target.
   */
  positionAgeSeconds(target: PublishedTrafficTarget, now: number): number {
    let receivedAt = this.#receivedAt.get(target) ?? now;
    return target.positionAgeSeconds + Math.max(0, now - receivedAt) / 1000;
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
    this.#receivedAt.set(target, this.now());
  }

  #receiveOwnship(gps: GpsInstruments | null): void {
    if (!gps || gps.stale || gps.altitudeMeters === null) return;
    this.trails.applyOwnship(gps.altitudeMeters, this.now());
  }

  /**
   * Removes the trails and all altitudes when the page shows another mode or after a seek. The target
   * can be the same as before, but its clock is different.
   */
  clearHistory(): void {
    this.trails = new TrafficTrails();
  }

  subscribe(subscriber: TrafficSubscriber): () => void {
    this.#subscribers.add(subscriber);

    return () => {
      this.#subscribers.delete(subscriber);
    };
  }
}
