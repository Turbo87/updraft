import { describe, expect, it } from 'vitest';

import { NO_FUEL } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { engineSummary } from './engine-label.js';

describe('engineSummary()', () => {
  let fuel = { capacityLiters: 15.7, consumptionLitersPerHour: 16, armMeters: 0.492 };

  it('names the engine and the fuel capacity', () => {
    expect(
      engineSummary({ engine: { type: 'sustainer', drive: 'petrol' }, fuel }, metricUnits),
    ).toBe('Sustainer, petrol, 15.7\u00a0L');
    expect(
      engineSummary({ engine: { type: 'selfLaunch', drive: 'jet' }, fuel: NO_FUEL }, metricUnits),
    ).toBe('Self-launch, jet');
  });

  it('names no fuel capacity for an engine without fuel', () => {
    expect(
      engineSummary({ engine: { type: 'selfLaunch', drive: 'electric' }, fuel }, metricUnits),
    ).toBe('Self-launch, electric');
    expect(engineSummary({ engine: { type: 'none' }, fuel }, metricUnits)).toBe('No engine');
    expect(engineSummary({ engine: null, fuel }, metricUnits)).toBe('Not set');
  });
});
