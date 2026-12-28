import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import SettingsIndexScreen from './SettingsIndexScreen.svelte';

describe('SettingsIndexScreen.svelte', () => {
  it.each([320, 413, 915])('keeps grouped inset navigation cards at width %s', async (width) => {
    await withViewport(async () => {
      await page.viewport(width, 600);
      render(SettingsIndexScreen, { updateCount: 2 });
      let nav = page.getByRole('navigation', { name: 'Settings' }).element();
      let navBounds = nav.getBoundingClientRect();
      let links = [...nav.querySelectorAll('a')];
      expect(links).toHaveLength(8);
      expect(navBounds.left).toBe((width - Math.min(width, 544)) / 2 + 20);
      expect(navBounds.right).toBe(width - navBounds.left);
      for (let [index, link] of links.entries()) {
        let bounds = link.getBoundingClientRect();
        expect([bounds.left, bounds.right, bounds.height]).toEqual([
          navBounds.left,
          navBounds.right,
          56,
        ]);
        expect(getComputedStyle(link).borderRadius).toBe('0px');
        if (index > 0) {
          expect(bounds.top - links[index - 1].getBoundingClientRect().bottom).toBe(
            [4, 6].includes(index) ? 24 : 0,
          );
        }
      }
    });
  });

  it('links to every settings section and back to the Main Menu', async () => {
    render(SettingsIndexScreen, { language: 'English' });

    await expect
      .element(page.getByRole('link', { name: 'Back to main menu' }))
      .toHaveAttribute('href', '/menu');
    await expect
      .element(page.getByRole('link', { name: 'Language English' }))
      .toHaveAttribute('href', '/settings/language');
    await expect
      .element(page.getByRole('link', { name: 'Units' }))
      .toHaveAttribute('href', '/settings/units');
    await expect
      .element(page.getByRole('link', { name: 'Map', exact: true }))
      .toHaveAttribute('href', '/settings/map');
    await expect
      .element(page.getByRole('link', { name: 'Data', exact: true }))
      .toHaveAttribute('href', '/settings/data');
    await expect
      .element(page.getByRole('link', { name: 'Waypoints', exact: true }))
      .not.toBeInTheDocument();
    await expect
      .element(page.getByRole('link', { name: 'Vario', exact: true }))
      .toHaveAttribute('href', '/settings/vario');
    await expect
      .element(page.getByRole('link', { name: 'Traffic', exact: true }))
      .toHaveAttribute('href', '/settings/traffic');
    await expect.element(page.getByRole('spinbutton')).not.toBeInTheDocument();
    await expect.element(page.getByRole('link', { name: 'Airspace' })).not.toBeInTheDocument();
    await expect
      .element(page.getByRole('link', { name: 'External devices' }))
      .toHaveAttribute('href', '/settings/devices');
  });

  it('links to the flights settings only on Android', async () => {
    let screen = await render(SettingsIndexScreen, { android: true });
    let link = page.getByRole('link', { name: 'Flights' });
    await expect.element(link).toHaveAttribute('href', '/settings/flights');

    await screen.rerender({ android: false });
    await expect.element(link).not.toBeInTheDocument();
  });

  it('keeps an unavailable language visible as an unknown value', async () => {
    render(SettingsIndexScreen, {});

    await expect.element(page.getByRole('link', { name: 'Language —' })).toBeVisible();
  });
});

it('shows the update count and removes it when no updates remain', async () => {
  let screen = await render(SettingsIndexScreen, { updateCount: 2 });
  await expect
    .element(page.getByRole('link', { name: 'Data 2 updates', exact: true }))
    .toHaveAttribute('href', '/settings/data');
  await screen.rerender({ updateCount: 1 });
  await expect
    .element(page.getByRole('link', { name: 'Data 1 update', exact: true }))
    .toBeVisible();
  await screen.rerender({ updateCount: 0 });
  await expect.element(page.getByRole('link', { name: 'Data', exact: true })).toBeVisible();
});
