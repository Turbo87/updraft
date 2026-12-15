import type { PolarPoint } from '#lib/protocol/generated/PolarPoint.js';
import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { QuantityField } from '#lib/quantity-field.svelte.js';
import { massQuantity, sinkQuantity, speedQuantity } from '#lib/quantity.js';

/** The values in the fields, until the pilot saves them together. */
export class PolarDraft {
  readonly points: [PolarPointFields, PolarPointFields, PolarPointFields];
  readonly mass: QuantityField;
  #saved: PolarValues | null;

  constructor(saved: PolarValues | null, units: UnitSettings) {
    this.#saved = saved;
    this.points = [pointFields(units), pointFields(units), pointFields(units)];
    this.mass = new QuantityField(massQuantity(units.mass));
    this.fill(saved);
  }

  /** The polar, or `null` while a value is missing. The glide calculation can still reject it. */
  polar = $derived.by<PolarValues | null>(() => {
    let [first, second, third] = this.points.map(pointValues);
    let referenceMassKilograms = this.mass.value;
    if (!first || !second || !third || referenceMassKilograms === null) return null;
    return { points: [first, second, third], referenceMassKilograms };
  });

  /** Whether all fields are empty. */
  get empty(): boolean {
    let fields = [...this.points.flatMap(({ speed, sink }) => [speed, sink]), this.mass];
    return fields.every(({ text }) => text.trim() === '');
  }

  /** Whether the fields differ from the saved polar. */
  get changed(): boolean {
    if (this.polar === null) return !(this.empty && this.#saved === null);
    return !isSamePolar(this.polar, this.#saved);
  }

  fill(polar: PolarValues | null): void {
    for (let [index, { speed, sink }] of this.points.entries()) {
      speed.fill(polar?.points[index]?.speedMetersPerSecond);
      sink.fill(polar?.points[index]?.sinkMetersPerSecond);
    }
    this.mass.fill(polar?.referenceMassKilograms);
  }

  /** Goes back to the saved polar. */
  discard(): void {
    this.fill(this.#saved);
  }
}

type PolarPointFields = { speed: QuantityField; sink: QuantityField };

function pointFields(units: UnitSettings): PolarPointFields {
  return {
    speed: new QuantityField(speedQuantity(units.speed)),
    sink: new QuantityField(sinkQuantity(units.verticalSpeed)),
  };
}

function pointValues({ speed, sink }: PolarPointFields): PolarPoint | null {
  if (speed.value === null || sink.value === null) return null;
  // Some sources give the sink as a negative vertical speed.
  return {
    speedMetersPerSecond: speed.value,
    sinkMetersPerSecond: Math.abs(sink.value),
  };
}

export function isSamePolar(first: PolarValues | null, second: PolarValues | null): boolean {
  if (first === null || second === null) return first === second;
  return (
    first.referenceMassKilograms === second.referenceMassKilograms &&
    first.points.every((point, index) => {
      let other = second.points[index]!;
      return (
        point.speedMetersPerSecond === other.speedMetersPerSecond &&
        point.sinkMetersPerSecond === other.sinkMetersPerSecond
      );
    })
  );
}
