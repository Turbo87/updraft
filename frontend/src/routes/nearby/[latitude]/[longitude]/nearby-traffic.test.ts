import { describe, expect, it } from 'vitest';

import { trafficTarget } from '#lib/traffic.fixture.js';
import {
  formatTrafficAlarmLevel,
  formatTrafficId,
  formatTrafficName,
  formatTrafficType,
} from './nearby-traffic';

it('formats a canonical traffic ID for display', () => {
  expect(formatTrafficId('flarm:ABC123')).toBe('FLARM ABC123');
  expect(formatTrafficId('unknown')).toBe('unknown');
});

it('formats a traffic type for the selected locale', () => {
  expect(formatTrafficType('towPlane', 'en')).toBe('Tow plane');
  expect(formatTrafficType('towPlane', 'de')).toBe('Schleppflugzeug');
});

it('formats a traffic alarm level for the selected locale', () => {
  expect(formatTrafficAlarmLevel('important', 'en')).toBe('Important');
  expect(formatTrafficAlarmLevel('important', 'de')).toBe('Wichtig');
});

describe('formatTrafficName()', () => {
  let flarmnet = {
    flarmId: 'ABC123',
    callSign: 'DB',
    registration: 'D-1234',
    planeType: 'LS 8',
    pilotName: '',
    airfield: '',
    frequency: '',
  };

  it('joins the callsign and the registration', () => {
    let target = trafficTarget('flarm:ABC123', {
      broadcastIdentity: { callsign: 'LIVE', registration: 'D-5678' },
      flarmnet,
    });

    expect(formatTrafficName('flarm:ABC123', target)).toBe('LIVE · D-5678');
  });

  it('takes each missing broadcast field from FlarmNet', () => {
    let target = trafficTarget('flarm:ABC123', {
      broadcastIdentity: { callsign: 'LIVE', registration: '' },
      flarmnet,
    });

    expect(formatTrafficName('flarm:ABC123', target)).toBe('LIVE · D-1234');
  });

  it('shows one field when the other is missing', () => {
    let target = trafficTarget('flarm:ABC123', { flarmnet: { ...flarmnet, callSign: '' } });

    expect(formatTrafficName('flarm:ABC123', target)).toBe('D-1234');
  });

  it('shows the traffic ID without a callsign and a registration', () => {
    expect(formatTrafficName('flarm:ABC123', trafficTarget('flarm:ABC123'))).toBe('FLARM ABC123');
    expect(formatTrafficName('flarm:ABC123', null)).toBe('FLARM ABC123');
  });
});
