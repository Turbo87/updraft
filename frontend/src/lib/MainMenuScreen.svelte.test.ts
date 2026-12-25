import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import MainMenuScreen from './MainMenuScreen.svelte';

const props = {
  aircraft: { registration: 'D-0008', summary: 'LS 8, 18 m' },
  pilot: 'Otto',
  macCready: { value: '1.5', unit: 'm/s' },
  bugs: 10,
  water: { value: '128', unit: 'L' },
  onOpenPerformance: () => {},
  qnh: 1013,
  onOpenQnh: () => {},
  onOpenTask: () => {},
  onOpenWeather: () => {},
  onOpenReplay: () => {},
  onNewFlight: () => {},
};

describe('MainMenuScreen.svelte', () => {
  it('links to every menu section and back to the Flight View', async () => {
    render(MainMenuScreen, { ...props, buildDate: '15 Aug 2026' });

    await expect
      .element(page.getByRole('heading', { name: 'Main menu', exact: true }))
      .toBeVisible();
    await expect
      .element(page.getByRole('link', { name: 'Back to flight view' }))
      .toHaveAttribute('href', '/');
    await expect
      .element(page.getByRole('link', { name: 'Navigation' }))
      .toHaveAttribute('href', '/navigation');
    await expect.element(page.getByRole('link', { name: 'Task' })).toHaveAttribute('href', '/task');
    await expect
      .element(page.getByRole('link', { name: 'Weather' }))
      .toHaveAttribute('href', '/weather');
    await expect
      .element(page.getByRole('link', { name: 'D-0008 LS 8, 18 m' }))
      .toHaveAttribute('href', '/aircraft');
    await expect
      .element(page.getByRole('link', { name: 'Flights' }))
      .toHaveAttribute('href', '/flights');
    await expect
      .element(page.getByRole('link', { name: 'Pilot Otto' }))
      .toHaveAttribute('href', '/pilot');
    await expect
      .element(page.getByRole('link', { name: 'Settings' }))
      .toHaveAttribute('href', '/settings');
    await expect
      .element(page.getByRole('link', { name: 'About 15 Aug 2026' }))
      .toHaveAttribute('href', '/about');
    expect(
      page.getByRole('navigation', { name: 'Main menu' }).element().querySelectorAll('a'),
    ).toHaveLength(14);
  });

  it('shows the Developer row only in developer mode', async () => {
    let { rerender } = await render(MainMenuScreen, props);
    await expect.element(page.getByRole('link', { name: 'Settings' })).toBeVisible();
    let link = page.getByRole('link', { name: 'Developer' });
    await expect.element(link).not.toBeInTheDocument();

    await rerender({ developerMode: true });
    await expect.element(link).toHaveAttribute('href', '/developer');
  });

  it('warns when the takeoff mass is too high', async () => {
    let { rerender } = await render(MainMenuScreen, props);
    await expect
      .element(page.getByRole('link', { name: /^Flight setup$/ }))
      .toHaveAttribute('href', '/flight-setup');

    await rerender({ tooHeavy: true });
    await expect
      .element(page.getByRole('link', { name: 'Flight setup Takeoff mass is too high' }))
      .toBeVisible();
  });

  it('links to the aircraft list before the aircraft are known', async () => {
    render(MainMenuScreen, { ...props, aircraft: undefined });

    await expect
      .element(page.getByRole('link', { name: /^Aircraft$/ }))
      .toHaveAttribute('href', '/aircraft');
  });

  it('keeps an unavailable build date visible as an unknown value', async () => {
    render(MainMenuScreen, props);

    await expect.element(page.getByRole('link', { name: 'About —' })).toBeVisible();
  });

  it('calls the QNH handler instead of following the link', async () => {
    let onOpenQnh = vi.fn();
    render(MainMenuScreen, { ...props, onOpenQnh });
    let link = page.getByRole('link', { name: 'QNH 1013 hPa' });
    await expect.element(link).toHaveAttribute('href', '/qnh');

    await link.click();

    expect(onOpenQnh).toHaveBeenCalledOnce();
  });

  it.each(['MC 1.5 m/s', 'Bugs 10 %', 'Water 128 L'])(
    'calls the performance handler from "%s" instead of following the link',
    async (name) => {
      let onOpenPerformance = vi.fn();
      render(MainMenuScreen, { ...props, onOpenPerformance });
      let link = page.getByRole('link', { name });
      await expect.element(link).toHaveAttribute('href', '/performance');

      await link.click();

      expect(onOpenPerformance).toHaveBeenCalledOnce();
    },
  );

  it('hides the water without tanks', async () => {
    render(MainMenuScreen, { ...props, water: null });
    await expect.element(page.getByRole('link', { name: 'Bugs' })).toBeVisible();
    await expect.element(page.getByRole('link', { name: 'Water' })).not.toBeInTheDocument();
  });

  it('opens a replay and shows the file of the current one without New flight', async () => {
    let onOpenReplay = vi.fn();
    let { rerender } = await render(MainMenuScreen, { ...props, onOpenReplay });

    await page.getByRole('link', { name: 'Replay' }).click();
    expect(onOpenReplay).toHaveBeenCalledOnce();

    await rerender({ replayFile: 'Flight.igc', onNewFlight: undefined });
    await expect.element(page.getByRole('link', { name: 'Replay Flight.igc' })).toBeVisible();
    await expect.element(page.getByRole('button', { name: 'New flight' })).not.toBeInTheDocument();
    await expect.element(page.getByText('Weather')).toBeVisible();
    await expect.element(page.getByRole('link', { name: 'Weather' })).not.toBeInTheDocument();
  });

  it('opens the task editor, also in a replay', async () => {
    let onOpenTask = vi.fn();
    render(MainMenuScreen, { ...props, replayFile: 'Flight.igc', onOpenTask });
    await page.getByRole('link', { name: 'Task' }).click();
    expect(onOpenTask).toHaveBeenCalledOnce();
  });

  it('opens the weather view', async () => {
    let onOpenWeather = vi.fn();
    render(MainMenuScreen, { ...props, onOpenWeather });
    await page.getByRole('link', { name: 'Weather' }).click();
    expect(onOpenWeather).toHaveBeenCalledOnce();
  });

  it('calls the quit handler from the quit action', async () => {
    let onQuit = vi.fn();
    render(MainMenuScreen, { ...props, onQuit });

    await page.getByRole('button', { name: 'Quit Updraft' }).click();

    expect(onQuit).toHaveBeenCalledOnce();
  });

  it('calls the new flight handler from the new flight action', async () => {
    let onNewFlight = vi.fn();
    render(MainMenuScreen, { ...props, onNewFlight });

    await page.getByRole('button', { name: 'New flight' }).click();

    expect(onNewFlight).toHaveBeenCalledOnce();
  });
});
