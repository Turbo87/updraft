import type { ComponentProps } from 'svelte';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficIdentity } from '#lib/protocol/generated/TrafficIdentity.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import TrafficHeader from './TrafficHeader.svelte';

const ID = 'DD1234';
const competitionId = 'AB';
const registration = 'D-1234';
const pilot = 'Jane Doe';
const aircraftModel = 'LS 8';
const target = trafficTarget(ID, {
  identity: { competitionId, registration, pilot, aircraftModel },
});

function createStore(...targets: PublishedTrafficTarget[]): TrafficStore {
  let traffic = new TrafficStore();
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  return traffic;
}

function renderHeader(props: Partial<ComponentProps<typeof TrafficHeader>> = {}) {
  let shownTarget = 'target' in props ? props.target : target;
  // `render()` has an option `target` of its own, so the props need the `props` option.
  return render(TrafficHeader, {
    props: {
      id: ID,
      target,
      traffic: createStore(...(shownTarget ? [shownTarget] : [])),
      locale: 'en',
      compact: false,
      onBack: () => {},
      onClose: () => {},
      ...props,
    },
  });
}

function readHeader() {
  let text = (selector: string) => document.querySelector(selector)?.textContent?.trim();
  return { plate: text('.fin-plate'), title: text('h1'), names: text('.names') };
}

function plateSurface(): string {
  return getComputedStyle(document.querySelector('.fin-plate')!, '::before').backgroundColor;
}

describe('TrafficHeader.svelte', () => {
  it('shows the pilot from WeGlide only without another source of a pilot', async () => {
    let unknown = trafficTarget(ID, { identity: { competitionId, registration, aircraftModel } });
    let { rerender } = await renderHeader({ target: unknown, weglidePilot: 'Lena Vogt' });
    expect(readHeader()).toEqual({ plate: 'AB', title: 'Lena Vogt', names: 'LS 8 · D-1234' });

    await rerender({ target });
    expect(readHeader()).toMatchObject({ title: 'Jane Doe' });

    await rerender({ target: trafficTarget(ID) });
    expect(readHeader()).toMatchObject({ title: 'Lena Vogt', names: undefined });
  });

  it.each<[string, TrafficIdentity, ReturnType<typeof readHeader>]>([
    [
      'all names',
      { competitionId, registration, pilot, aircraftModel },
      { plate: 'AB', title: 'Jane Doe', names: 'LS 8 · D-1234' },
    ],
    [
      'no pilot',
      { competitionId, registration, aircraftModel },
      { plate: 'AB', title: 'LS 8', names: 'D-1234' },
    ],
    [
      'no competition ID',
      { registration, pilot, aircraftModel },
      { plate: 'D-1234', title: 'Jane Doe', names: 'LS 8' },
    ],
    [
      'only a registration and a model',
      { registration, aircraftModel },
      { plate: 'D-1234', title: 'LS 8', names: undefined },
    ],
    [
      'only a competition ID and a registration',
      { competitionId, registration },
      { plate: 'AB', title: 'Glider', names: 'D-1234' },
    ],
    ['only a competition ID', { competitionId }, { plate: 'AB', title: 'Glider', names: 'DD1234' }],
    [
      'only a registration',
      { registration },
      { plate: 'D-1234', title: 'Glider', names: 'DD1234' },
    ],
    ['no names', {}, { plate: '', title: 'Glider', names: 'DD1234' }],
  ])('shows a target with %s', async (_, identity, expected) => {
    await renderHeader({ target: { ...target, identity } });

    expect(readHeader()).toEqual(expected);
  });

  it.each<[TrafficType, 'en' | 'de', string]>([
    ['towPlane', 'de', 'Schleppflugzeug'],
    ['unknown', 'en', 'Unknown aircraft'],
    ['unknown', 'de', 'Unbekanntes Flugzeug'],
  ])('names the type %s in %s', async (trafficType, locale, title) => {
    await renderHeader({ target: trafficTarget(ID, { trafficType }), locale });

    expect(readHeader().title).toBe(title);
    expect(document.querySelector('.fin-plate .traffic-symbol')).not.toBeNull();
  });

  it('shows a random ID', async () => {
    let id = 'random:ABC123';
    await renderHeader({ id, target: trafficTarget(id) });

    expect(readHeader()).toEqual({ plate: '', title: 'Glider', names: 'RANDOM ABC123' });
  });

  it('shows only the plate and the first line when compact', async () => {
    await renderHeader({ compact: true });

    expect(readHeader()).toEqual({ plate: 'AB', title: 'Jane Doe', names: undefined });
  });

  it('shows the ID without a target and then keeps its height', async () => {
    let { container, rerender } = await renderHeader({ target: undefined });
    expect(readHeader()).toEqual({ plate: undefined, title: 'DD1234', names: undefined });
    let header = container.querySelector('header')!;
    let height = header.clientHeight;

    await rerender({ target });

    expect(readHeader().title).toBe('Jane Doe');
    expect(header.clientHeight).toBe(height);
  });

  it('keeps long names inside the header', async () => {
    let identity = {
      registration: 'D-KABCDEFGHIJK',
      pilot: 'Maximiliane Musterfrau-Beispielmann',
      aircraftModel: 'Schempp-Hirth Duo Discus XLT',
    };
    let { container } = await renderHeader({ target: { ...target, identity } });
    container.style.width = '320px';

    let header = container.querySelector('header')!;
    expect(header.scrollWidth).toBe(header.clientWidth);
    let titleWidth = container.querySelector('h1')!.clientWidth;
    expect(titleWidth).toBeGreaterThan(80);
  });

  it('goes back and closes', async () => {
    let onBack = vi.fn();
    let onClose = vi.fn();
    await renderHeader({ onBack, onClose });

    await page.getByRole('button', { name: 'Back', exact: true }).click();
    expect(onBack).toHaveBeenCalledOnce();
    await page.getByRole('button', { name: 'Back to map' }).click();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it.each<[string, Partial<PublishedTrafficTarget>, string, string]>([
    ['a direct target', {}, 'Direct reception', ''],
    ['a WeGlide Live target', { source: 'ogn', positionAgeSeconds: 14 }, 'WeGlide Live', '14 s'],
    [
      'a stale direct target',
      { stale: true, positionAgeSeconds: 8 },
      'Direct reception, Stale',
      '8 s',
    ],
    [
      'an old WeGlide Live target',
      { source: 'ogn', stale: true, old: true, positionAgeSeconds: 130 },
      'WeGlide Live, Stale',
      '2 min',
    ],
  ])('shows the receiver of %s', async (_, overrides, name, age) => {
    await renderHeader({ target: { ...target, ...overrides } });

    let icon = page.getByRole('img', { name, exact: true });
    await expect.element(icon).toBeVisible();
    expect(document.querySelector('.receiver')!.textContent.trim()).toBe(age);
  });

  it('shows no receiver when compact or without a target', async () => {
    let { rerender } = await renderHeader({ compact: true });
    expect(document.querySelector('.receiver')).toBeNull();

    await rerender({ compact: false, target: undefined });
    expect(document.querySelector('.receiver')).toBeNull();
  });

  it('shows the advancing age of a target that leaves the traffic', async () => {
    vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
    try {
      let traffic = createStore(target);
      await renderHeader({ traffic });
      let receiver = page.getByRole('img', { name: 'Direct reception' });
      await expect.element(receiver).toHaveAccessibleName('Direct reception');

      let value = { upserts: [], removed: [ID] };
      traffic.apply({ topic: 'traffic', value: { type: 'delta', value } });
      await expect.element(receiver).toHaveAccessibleName('Direct reception, Stale');

      vi.advanceTimersByTime(7_000);
      await expect.element(page.getByText('7 s', { exact: true })).toBeVisible();
    } finally {
      vi.useRealTimers();
    }
  });

  it('shows the age of a target that went silent before the page opened', async () => {
    vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
    try {
      let silent = { ...target, positionAgeSeconds: 5, stale: true };
      let traffic = createStore(silent);
      vi.advanceTimersByTime(40_000);
      await renderHeader({ target: silent, traffic });

      await expect.element(page.getByText('45 s', { exact: true })).toBeVisible();
    } finally {
      vi.useRealTimers();
    }
  });

  it('advances the age of the position in a replay', async () => {
    vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
    try {
      let traffic = new TrafficStore();
      let report = () => {
        let value = { ...target, positionAgeSeconds: 2, stale: true };
        traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [value] } });
        return value;
      };
      let clock = (seconds: number) =>
        traffic.apply({
          topic: 'replay',
          value: {
            fileName: 'Flight.igc',
            unixMilliseconds: 1_783_168_772_000 + seconds * 1000,
            seek: null,
            playback: 'playing',
            speed: 50,
          },
        });
      clock(100);
      let { rerender } = await renderHeader({ target: report(), traffic });
      await expect.element(page.getByText('2 s', { exact: true })).toBeVisible();

      clock(130);
      vi.advanceTimersByTime(1_000);
      await expect.element(page.getByText('32 s', { exact: true })).toBeVisible();

      // The clock stands still during a pause.
      vi.advanceTimersByTime(10_000);
      await expect.element(page.getByText('32 s', { exact: true })).toBeVisible();

      // A seek back ends with an earlier clock and a new snapshot.
      clock(10);
      await rerender({ target: report() });
      await expect.element(page.getByText('2 s', { exact: true })).toBeVisible();
    } finally {
      vi.useRealTimers();
    }
  });

  it('shows only the names of a target that is not in the traffic after a seek', async () => {
    let traffic = createStore(target);
    await renderHeader({ traffic });

    traffic.clearHistory();
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [] } });

    let receiver = page.getByRole('img', { name: 'Direct reception, Stale' });
    await expect.element(receiver).toBeVisible();
    expect(document.querySelector('.receiver')!.textContent.trim()).toBe('');
    expect(readHeader()).toEqual({ plate: 'AB', title: 'Jane Doe', names: 'LS 8 · D-1234' });
  });

  it.each<[TrafficAlarmLevel, string]>([
    ['low', 'Alarm level Low'],
    ['important', 'Alarm level Important'],
    ['urgent', 'Alarm level Urgent'],
  ])('colors the plate for the warning level %s', async (alarmLevel, label) => {
    let { rerender } = await renderHeader();
    let surface = plateSurface();

    await rerender({ target: { ...target, alarmLevel } });
    await expect.element(page.getByText(label)).toBeInTheDocument();
    let warningSurface = plateSurface();
    expect(warningSurface).not.toBe(surface);
    expect(document.querySelector('.receiver')).not.toBeNull();

    await rerender({ compact: true });
    await expect.element(page.getByText(label)).toBeInTheDocument();
    expect(plateSurface()).toBe(warningSurface);
  });

  it.each<[string, Partial<PublishedTrafficTarget>, boolean]>([
    ['with an unknown alarm level', { alarmLevel: 'unknown' }, true],
    ['that left the traffic', { alarmLevel: 'urgent' }, false],
  ])('shows no warning for a target %s', async (_, overrides, available) => {
    let { rerender } = await renderHeader();
    let surface = plateSurface();

    let changed = { ...target, ...overrides };
    await rerender({ target: changed, traffic: available ? createStore(changed) : createStore() });

    expect(plateSurface()).toBe(surface);
    await expect.element(page.getByText('Alarm level')).not.toBeInTheDocument();
  });
});
