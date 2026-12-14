import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';

import { describe, expect, it } from 'vitest';

import { LS8_15M_POLAR, LS8_18M_POLAR, polarValuesFixture } from '#lib/polar.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { PolarDraft } from './polar-draft.svelte.js';

const LS8 = LS8_15M_POLAR.values;

function texts(draft: PolarDraft): string[] {
  return [...draft.points.flatMap(({ speed, sink }) => [speed.text, sink.text]), draft.mass.text];
}

describe('PolarDraft', () => {
  it('shows the saved polar in the display units', () => {
    expect(texts(new PolarDraft(LS8, metricUnits))).toEqual([
      ...['90', '0.60'],
      ...['130', '0.97'],
      ...['170', '1.92'],
      '346.5',
    ]);
    let units = { ...metricUnits, speed: 'kt', verticalSpeed: 'ft/min', mass: 'lb' } as const;
    expect(texts(new PolarDraft(LS8, units))).toEqual([
      ...['48.6', '118'],
      ...['70.2', '191'],
      ...['91.8', '378'],
      '763.9',
    ]);
  });

  it('keeps the exact value of a field that shows a rounded value', () => {
    let saved = structuredClone(LS8) as PolarValues;
    saved.points[0].sinkMetersPerSecond = 0.65361234;
    let draft = new PolarDraft(saved, metricUnits);
    expect(draft.changed).toBe(false);

    draft.points[0].sink.text = '0.7';
    expect(draft.changed).toBe(true);
    draft.points[0].sink.text = '0.654';
    expect(draft.changed).toBe(false);
    expect(draft.polar).toEqual(saved);

    draft.mass.text = '350';
    expect(draft.polar).toEqual({ ...saved, referenceMassKilograms: 350 });
  });

  it('accepts a decimal comma and a negative sink', () => {
    let draft = new PolarDraft(LS8, metricUnits);
    draft.points[1].sink.text = '-1,1';
    expect(draft.polar?.points[1].sinkMetersPerSecond).toBe(1.1);
  });

  it('has no polar while a value is missing or not a number', () => {
    let draft = new PolarDraft(LS8, metricUnits);
    for (let text of ['', 'abc']) {
      draft.points[2].speed.text = text;
      expect(draft.polar).toBeNull();
      expect(draft.changed).toBe(true);
      expect(draft.empty).toBe(false);
    }
  });

  it('takes the exact values of another polar and goes back to the saved one', () => {
    let draft = new PolarDraft(LS8, metricUnits);
    draft.fill(LS8_18M_POLAR.values);
    expect(draft.polar).toEqual(LS8_18M_POLAR.values);
    expect(draft.changed).toBe(true);
    draft.discard();
    expect(draft.polar).toEqual(LS8);
    expect(draft.changed).toBe(false);
  });

  it('starts empty without a saved polar', () => {
    let draft = new PolarDraft(null, metricUnits);
    expect(texts(draft)).toEqual(['', '', '', '', '', '', '']);
    expect(draft.empty).toBe(true);
    expect(draft.changed).toBe(false);

    let entered = [
      ['90', '0.6'],
      ['130', '0.97'],
      ['170', '1.92'],
    ] as const;
    for (let [index, [speed, sink]] of entered.entries()) {
      draft.points[index]!.speed.text = speed;
      draft.points[index]!.sink.text = sink;
    }
    expect(draft.polar).toBeNull();
    draft.mass.text = '346.5';
    let expected = polarValuesFixture(
      [
        [90, 0.6],
        [130, 0.97],
        [170, 1.92],
      ],
      346.5,
    );
    for (let [index, point] of expected.points.entries()) {
      expect(draft.polar?.points[index]?.speedMetersPerSecond).toBeCloseTo(
        point.speedMetersPerSecond,
        12,
      );
    }
    expect(draft.changed).toBe(true);
  });
});
