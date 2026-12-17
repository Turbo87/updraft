import type { Pilot } from '#lib/protocol/generated/Pilot.js';
import type { Pilots } from '#lib/protocol/generated/Pilots.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class PilotsStore {
  /** `null` until the first topic arrives. */
  current = $state.raw<Pilots | null>(null);

  get active(): Pilot | undefined {
    return this.current?.pilots.find(({ id }) => id === this.current?.activePilotId);
  }

  apply(topic: Topic): void {
    if (topic.topic === 'pilots') this.current = topic.value;
  }
}
