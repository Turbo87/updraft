import type { ComponentProps } from 'svelte';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficIdentity } from '#lib/protocol/generated/TrafficIdentity.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { metricUnits } from '#lib/settings.fixture.js';

import '../../../../../app.css';

import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import TrafficRow from './TrafficRow.svelte';

const ID = 'ABC123';
const ownship: GpsInstruments = {
  position: { latitudeDegrees: 50, longitudeDegrees: 6 },
  altitudeMeters: 1000,
  groundSpeedMetersPerSecond: 30,
  trackDegrees: 0,
  turnRateDegreesPerSecond: null,
  fixTime: null,
  stale: false,
};
const target = trafficTarget(ID, {
  altitudeMslMeters: 1250,
  trafficType: 'towPlane',
  identity: {
    competitionId: 'TOW',
    registration: 'D-EFGH',
    pilot: 'Jane Doe',
    aircraftModel: 'Robin DR400',
  },
});

function renderRow(props: Partial<ComponentProps<typeof TrafficRow>> = {}) {
  return render(TrafficRow, {
    traffic: { id: ID, target, available: true },
    trafficStore: new TrafficStore(),
    ownship,
    units: metricUnits,
    climbAverageMethod: 'smoothed20s',
    locale: 'en',
    ...props,
  });
}

function readRow() {
  let text = (selector: string) => document.querySelector(selector)?.textContent.trim();
  return { name: text('.name'), names: text('.names') };
}

/** Returns the text beside each receiver icon. It is empty for a current direct target. */
function readReceivers() {
  let ages = (selector: string) =>
    [...document.querySelectorAll(`${selector} .receiver`)].map(({ textContent }) =>
      textContent.trim(),
    );
  return { detail: ages('.detail'), values: ages('.values') };
}

const glider = trafficTarget(ID, {
  altitudeMslMeters: 1250,
  trafficType: 'glider',
  climb: { average20s: 0.4, average30s: 0.6, normalizedEma: 0.8, smoothed20s: 1.44 },
});

describe('TrafficRow.svelte', () => {
  it('shows a ring in the color of a buddy, which fades with a stale symbol', async () => {
    let { rerender } = await renderRow();
    let readRing = () => {
      let ring = document.querySelector('.buddy-ring');
      if (!ring) return null;
      let { borderTopColor, opacity } = getComputedStyle(ring);
      return [borderTopColor, opacity];
    };
    let nameStart = () => document.querySelector('.name')!.getBoundingClientRect().left;
    let start = nameStart();
    expect(readRing()).toBeNull();

    await rerender({ buddyColor: 'blue' });
    expect(readRing()).toEqual(['rgb(74, 111, 196)', '1']);
    expect(nameStart()).toBe(start);

    await rerender({ traffic: { id: ID, target, available: false } });
    expect(readRing()).toEqual(['rgb(74, 111, 196)', '0.45']);
  });

  it('links to the traffic details', async () => {
    await renderRow();

    await expect
      .element(page.getByRole('link', { name: /TOW · Jane Doe/ }))
      .toHaveAttribute('href', '/traffic/ABC123');
  });

  it.each<[string, TrafficIdentity, ReturnType<typeof readRow>]>([
    ['all names', target.identity, { name: 'TOW · Jane Doe', names: 'Robin DR400 · D-EFGH' }],
    [
      'no competition ID',
      { registration: 'D-EFGH', aircraftModel: 'Robin DR400' },
      { name: 'D-EFGH · Robin DR400', names: undefined },
    ],
    ['no names', {}, { name: 'Tow plane', names: 'ABC123' }],
  ])('shows a target with %s', async (_, identity, expected) => {
    await renderRow({ traffic: { id: ID, target: { ...target, identity }, available: true } });

    expect(readRow()).toEqual(expected);
  });

  it('shows an unknown aircraft with a random ID', async () => {
    let id = 'random:ABC123';
    let target = trafficTarget(id, { trafficType: 'unknown' });
    await renderRow({ traffic: { id, target, available: true }, locale: 'de' });

    expect(readRow()).toEqual({ name: 'Unbekanntes Flugzeug', names: 'RANDOM ABC123' });
  });

  it('keeps long names and the receiver inside the row', async () => {
    let identity = {
      competitionId: 'MM7',
      registration: 'D-KABCDEFGHIJK',
      pilot: 'Maximiliane Musterfrau-Beispielmann',
      aircraftModel: 'Schempp-Hirth Duo Discus XLT',
    };
    let long = { ...glider, identity, source: 'ogn' as const, positionAgeSeconds: 14 };
    let { container } = await renderRow({ traffic: { id: ID, target: long, available: true } });
    container.style.width = '320px';

    let row = container.querySelector('a')!;
    expect(row.scrollWidth).toBe(row.clientWidth);
    let receiver = container.querySelector('.receiver')!.getBoundingClientRect();
    let values = container.querySelector('.values')!.getBoundingClientRect();
    expect(receiver.right).toBeLessThanOrEqual(values.left);
    expect(container.querySelector('.names')!.clientWidth).toBeGreaterThan(40);
  });

  it.each<[string, Partial<PublishedTrafficTarget>, string, ReturnType<typeof readReceivers>]>([
    ['a direct target', {}, 'Direct reception', { detail: [''], values: [] }],
    [
      'a WeGlide Live target',
      { source: 'ogn', positionAgeSeconds: 14 },
      'WeGlide Live',
      { detail: ['14 s'], values: [] },
    ],
    [
      'a stale target',
      { stale: true, positionAgeSeconds: 20 },
      'Direct reception, Stale',
      { detail: ['20 s'], values: [] },
    ],
    [
      'an old WeGlide Live target',
      { source: 'ogn', stale: true, old: true, positionAgeSeconds: 60 },
      'WeGlide Live, Stale',
      { detail: [], values: ['1 min'] },
    ],
  ])('shows the receiver of %s once', async (_, overrides, name, expected) => {
    let changed = { ...target, ...overrides };
    await renderRow({ traffic: { id: ID, target: changed, available: true } });

    await expect.element(page.getByRole('img', { name, exact: true })).toBeVisible();
    expect(readReceivers()).toEqual(expected);
  });

  it('shows the relative altitude above the MSL altitude', async () => {
    await renderRow({
      units: { ...metricUnits, altitude: 'ft', verticalSpeed: 'kt' },
    });

    let relative = page.getByText(/^\+820\s*ft$/);
    let msl = page.getByText('4101 ft', { exact: true });
    await expect.element(relative).toBeVisible();
    await expect.element(msl).toBeVisible();
    expect(relative.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(
      msl.element().getBoundingClientRect().top,
    );
  });

  it('shows a negative relative altitude with a minus sign', async () => {
    await renderRow({
      traffic: { id: ID, target: { ...target, altitudeMslMeters: 900 }, available: true },
    });

    await expect.element(page.getByText(/^−100\s*m$/)).toBeVisible();
  });

  it('shows no relative altitude without an ownship altitude', async () => {
    await renderRow({ ownship: null });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/[+−]\d/);
  });

  it('keeps the second line of an old target without other names', async () => {
    let old = { ...target, stale: true, old: true, positionAgeSeconds: 60 };
    let { container, rerender } = await renderRow({
      traffic: { id: ID, target: old, available: true },
    });
    let row = container.querySelector('a')!;
    let height = row.clientHeight;

    let identity = { registration: 'D-EFGH', aircraftModel: 'LS 8' };
    await rerender({ traffic: { id: ID, target: { ...old, identity }, available: true } });

    expect(readRow()).toEqual({ name: 'D-EFGH · LS 8', names: undefined });
    expect(row.clientHeight).toBe(height);
  });

  it('shows an unavailable target as stale', async () => {
    let warning = { ...target, alarmLevel: 'urgent' as const };
    await renderRow({ traffic: { id: ID, target: warning, available: false } });

    let icon = page.getByRole('img', { name: 'Direct reception, Stale' });
    await expect.element(icon).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/Unavailable/);
    let symbol = document.querySelector('.traffic-symbol')!;
    expect(symbol.classList).not.toContain('urgent');
  });

  it('replaces the altitude of an unavailable target after 60 seconds', async () => {
    vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
    try {
      let trafficStore = new TrafficStore();
      trafficStore.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
      await renderRow({ traffic: { id: ID, target, available: false }, trafficStore });

      vi.advanceTimersByTime(59_000);
      await expect.poll(readReceivers).toEqual({ detail: ['59 s'], values: [] });
      await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();

      vi.advanceTimersByTime(1_000);
      await expect.poll(readReceivers).toEqual({ detail: [], values: ['1 min'] });
      await expect.element(page.getByText('1250 m', { exact: true })).not.toBeInTheDocument();
    } finally {
      vi.useRealTimers();
    }
  });

  it('hides the altitude and the direction of an unavailable target after a seek', async () => {
    let trafficStore = new TrafficStore();
    let turned = { ...target, trackDegrees: 90 };
    trafficStore.apply({ topic: 'traffic', value: { type: 'snapshot', value: [turned] } });
    let props = { traffic: { id: ID, target: turned, available: true }, trafficStore };
    let { rerender } = await renderRow(props);
    let direction = () => document.querySelector<HTMLElement>('.traffic-symbol')!.style.transform;
    expect(direction()).toBe('rotate(90deg)');

    trafficStore.clearHistory();
    await rerender({ traffic: { ...props.traffic, available: false } });

    await expect.poll(readReceivers).toEqual({ detail: [''], values: [] });
    expect(readRow()).toEqual({ name: 'TOW · Jane Doe', names: 'Robin DR400 · D-EFGH' });
    expect(document.querySelector('.values')).toBeNull();
    expect(direction()).toBe('');
  });

  it('shows the age instead of the altitude for an old position', async () => {
    let old = { ...glider, stale: true, old: true, positionAgeSeconds: 750 };
    await renderRow({ traffic: { id: ID, target: old, available: true } });

    await expect.element(page.getByText('12 min', { exact: true })).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/\d\s*m(\/s)?\b(?!in)/);
  });

  it('shows the average climb above the relative altitude for a glider', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: true } });

    let climb = page.getByText(/^\+1\.4\s*m\/s$/);
    let relative = page.getByText('+250 m');
    await expect.element(climb).toBeVisible();
    await expect.element(relative).toBeVisible();
    expect(climb.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(
      relative.element().getBoundingClientRect().top,
    );
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/1250/);
  });

  it('uses the climb average setting and the vertical speed unit', async () => {
    await renderRow({
      traffic: { id: ID, target: glider, available: true },
      climbAverageMethod: 'normalizedEma',
      units: { ...metricUnits, verticalSpeed: 'ft/min' },
    });

    await expect.element(page.getByText(/^\+157\s*ft\/min$/)).toBeVisible();
  });

  it('shows a sink with a minus sign', async () => {
    let sinking = { ...glider, climb: { ...glider.climb!, smoothed20s: -0.83 } };
    await renderRow({ traffic: { id: ID, target: sinking, available: true } });

    await expect.element(page.getByText(/^−0\.8\s*m\/s$/)).toBeVisible();
  });

  it('shows no climb for an unavailable target', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: false } });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/m\/s/);
  });

  it('shows the MSL altitude below the climb without an ownship altitude', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: true }, ownship: null });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
  });

  it.each([
    [6, 'rgb(231, 0, 11)'],
    [2.1, 'rgb(247, 114, 4)'],
    [0.3, 'rgb(69, 85, 108)'],
    [0.02, 'rgb(69, 85, 108)'],
    [-0.3, 'rgb(69, 85, 108)'],
    [-0.8, 'rgb(34, 154, 241)'],
    [-6, 'rgb(67, 45, 215)'],
  ])('shows a climb of %s m/s in the map color %s', async (smoothed20s, color) => {
    let target = { ...glider, climb: { ...glider.climb!, smoothed20s } };
    await renderRow({ traffic: { id: ID, target, available: true } });

    await expect.element(page.getByText(/^[+−]?\d\.\d\s*m\/s$/)).toHaveStyle({ color });
  });

  it('keeps the climb color of a target with a warning', async () => {
    let target = {
      ...glider,
      alarmLevel: 'urgent' as const,
      climb: { ...glider.climb!, smoothed20s: 6 },
    };
    await renderRow({ traffic: { id: ID, target, available: true } });

    await expect.element(page.getByText(/^\+6\.0\s*m\/s$/)).toHaveStyle({
      color: 'rgb(231, 0, 11)',
    });
  });
});
