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

  current = new SvelteMap<string, PublishedTrafficTarget>();
  initialized = $state(false);
  trails = new TrafficTrails();

  apply(topic: Topic): void {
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

    this.trails.apply(topic.value, performance.now());
    this.initialized = true;

    for (let subscriber of this.#subscribers) {
      subscriber(topic.value, this.current);
    }
  }

  /**
   * Removes the trails when the page shows another mode. Two modes can have the same target, but
   * their clocks are different.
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
