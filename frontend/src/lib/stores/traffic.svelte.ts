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

  current = new SvelteMap<string, PublishedTrafficTarget>();
  initialized = $state(false);
  trails = new TrafficTrails();

  /**
   * The time for the fade of the trails, in milliseconds. A replay uses its clock, so the trails
   * fade at its speed and not during a pause. The clock can be up to 1 s behind the traffic.
   */
  now(): number {
    return this.#replayClock ?? performance.now();
  }

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.#replayClock = topic.value?.unixMilliseconds ?? null;
    if (topic.topic !== 'traffic') return;

    if (topic.value.type === 'snapshot') {
      this.current.clear();
      for (let target of topic.value.value) {
        this.current.set(target.id, target);
      }
    } else {
      for (let target of topic.value.value.upserts) {
        this.current.set(target.id, target);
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

  /**
   * Removes the trails when the page shows another mode or after a seek. The target can be the same as
   * before, but its clock is different.
   */
  clearTrails(): void {
    this.trails = new TrafficTrails();
  }

  subscribe(subscriber: TrafficSubscriber): () => void {
    this.#subscribers.add(subscriber);

    return () => {
      this.#subscribers.delete(subscriber);
    };
  }
}
