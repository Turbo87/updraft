import type { PolarPoint } from '#lib/protocol/generated/PolarPoint.js';
import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
import type { Quantity } from '#lib/quantity.js';

import {
  formatQuantity,
  massQuantity,
  parseQuantity,
  sinkQuantity,
  speedQuantity,
} from '#lib/quantity.js';

/** One number of the polar as the pilot sees it. */
class PolarField {
  #filled = $state.raw<{ value: number; text: string } | null>(null);
  text = $state('');

  constructor(readonly quantity: Quantity) {}

  /** The SI value, or `null` if the text is not a number. */
  get value(): number | null {
    // The text is rounded. An unchanged text keeps the exact value.
    if (this.#filled?.text === this.text) return this.#filled.value;
    return parseQuantity(this.text, this.quantity);
  }

  fill(value: number | undefined): void {
    this.#filled =
      value === undefined ? null : { value, text: formatQuantity(value, this.quantity) };
    this.text = this.#filled?.text ?? '';
  }
}

/** The values in the fields, until the pilot saves them together. */
export class PolarDraft {
  readonly points: [PolarPointFields, PolarPointFields, PolarPointFields];
  readonly mass: PolarField;
  #saved: PolarValues | null;

  constructor(saved: PolarValues | null, units: UnitSettings) {
    this.#saved = saved;
    this.points = [pointFields(units), pointFields(units), pointFields(units)];
    this.mass = new PolarField(massQuantity(units.mass));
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

type PolarPointFields = { speed: PolarField; sink: PolarField };

function pointFields(units: UnitSettings): PolarPointFields {
  return {
    speed: new PolarField(speedQuantity(units.speed)),
    sink: new PolarField(sinkQuantity(units.verticalSpeed)),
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
