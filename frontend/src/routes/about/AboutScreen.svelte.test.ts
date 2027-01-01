import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import AboutScreen from './AboutScreen.svelte';

const BUILD_TIMESTAMP = '2026-08-12T07:14:22.000Z';
const FULL_COMMIT_SHA = 'a1c93f456789abcdef0123456789abcdef012345';
const props = {
  attributions: [],
  locale: 'en',
  timestamp: BUILD_TIMESTAMP,
  developerMode: false,
  onUnlock: async () => {},
};

it('shows build details, source links, credits, and licence information', async () => {
  render(AboutScreen, {
    ...props,
    attributions: [
      'Base map tiles by <a href="https://openfreemap.org">OpenFreeMap</a>, data © <a href="https://www.openstreetmap.org/copyright">OpenStreetMap contributors</a>.',
    ],
    commitSha: FULL_COMMIT_SHA,
  });

  await expect.element(page.getByRole('heading', { name: 'About' })).toBeInTheDocument();
  await expect.element(page.getByRole('img', { name: 'Updraft' })).toBeInTheDocument();
  await expect
    .element(page.getByRole('link', { name: 'a1c93f4' }))
    .toHaveAttribute('href', `https://github.com/Turbo87/updraft/commit/${FULL_COMMIT_SHA}`);
  let buildTime = page.getByText(
    new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'medium' }).format(
      new Date(BUILD_TIMESTAMP),
    ),
  );
  await expect.element(buildTime).toHaveAttribute('datetime', BUILD_TIMESTAMP);
  await expect
    .element(page.getByRole('link', { name: 'GitHub repository' }))
    .toHaveAttribute('href', 'https://github.com/Turbo87/updraft');
  await expect
    .element(page.getByRole('link', { name: 'Privacy policy' }))
    .toHaveAttribute('href', 'https://github.com/Turbo87/updraft/blob/main/PRIVACY.md');
  await expect
    .element(page.getByRole('link', { name: 'OpenFreeMap' }))
    .toHaveAttribute('href', 'https://openfreemap.org/');
  for (let linkName of ['a1c93f4', 'GitHub repository', 'Privacy policy', 'OpenFreeMap']) {
    let link = page.getByRole('link', { name: linkName });
    await expect.element(link).toHaveAttribute('target', '_blank');
    await expect.element(link).toHaveAttribute('rel', 'noopener noreferrer');
  }
  await expect.element(page.getByRole('heading', { name: 'Licences' })).toBeInTheDocument();
});

it('shows an unknown version and omits empty data credits', async () => {
  render(AboutScreen, {
    ...props,
    attributions: [],
    commitSha: undefined,
  });

  await expect.element(page.getByText('Unknown version')).toBeInTheDocument();
  await expect.element(page.getByRole('heading', { name: 'Data credits' })).not.toBeInTheDocument();
});

it.each([413, 544, 915])('lays out About cards at viewport width %s', async (width) => {
  await withViewport(async (root) => {
    await page.viewport(width, 600);
    root.style.setProperty('--safe-area-left', '24px');
    root.style.setProperty('--safe-area-right', '12px');
    render(AboutScreen, {
      ...props,
      attributions: [
        'Map data © <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>.',
      ],
      commitSha: FULL_COMMIT_SHA,
    });
    for (let name of ['GitHub repository', 'OpenStreetMap']) {
      let link = page.getByRole('link', { name }).element() as HTMLAnchorElement;
      let bounds = link.getBoundingClientRect();
      let sectionBounds = link.closest('section')!.getBoundingClientRect();
      expect([bounds.left, bounds.right]).toEqual(
        width <= 544 ? [0, width] : [sectionBounds.left, sectionBounds.right],
      );
      expect([getComputedStyle(link).paddingLeft, getComputedStyle(link).paddingRight]).toEqual(
        width <= 544 ? ['44px', '28px'] : ['20px', '16px'],
      );
      expect(getComputedStyle(link).borderTopWidth).toBe('1px');
      link.focus();
      expect(link.matches(':focus-visible')).toBe(true);
      expect(getComputedStyle(link).outlineOffset).toBe('-2px');
    }
    let licenceSection = page
      .getByRole('heading', { name: 'Licences' })
      .element()
      .closest('section')!;
    let licence = licenceSection.querySelector('p')!;
    let bounds = licence.getBoundingClientRect();
    let sectionBounds = licenceSection.getBoundingClientRect();
    expect([bounds.left, bounds.right]).toEqual(
      width <= 544 ? [0, width] : [sectionBounds.left, sectionBounds.right],
    );
    expect(getComputedStyle(licence).paddingLeft).toBe(width <= 544 ? '44px' : '20px');
    expect(getComputedStyle(licence).paddingRight).toBe(width <= 544 ? '32px' : '20px');
  });
});

/** Clicks the build time row without a wait between the clicks. */
async function tapBuildTime(taps: number) {
  await page.getByText('Built', { exact: true }).click({ clickCount: taps });
}

it('turns on developer mode at the seventh tap on the build time', async () => {
  let onUnlock = vi.fn(async () => {});
  let { rerender } = await render(AboutScreen, { ...props, onUnlock });

  await tapBuildTime(6);
  expect(onUnlock).not.toHaveBeenCalled();
  await tapBuildTime(1);
  expect(onUnlock).toHaveBeenCalledOnce();
  let confirmation = page.getByRole('status');
  await expect.element(confirmation).not.toBeInTheDocument();

  await rerender({ developerMode: true });
  await expect.element(confirmation).toHaveTextContent('Developer mode is on.');
  await expect
    .element(page.getByRole('link', { name: 'Developer' }))
    .toHaveAttribute('href', '/developer');
  await tapBuildTime(7);
  expect(onUnlock).toHaveBeenCalledOnce();
});

it('ignores taps while developer mode is on', async () => {
  let onUnlock = vi.fn(async () => {});
  render(AboutScreen, { ...props, developerMode: true, onUnlock });

  await tapBuildTime(7);

  expect(onUnlock).not.toHaveBeenCalled();
  await expect.element(page.getByRole('status')).not.toBeInTheDocument();
});

it('shows an error when the unlock fails and accepts seven more taps', async () => {
  let onUnlock = vi.fn().mockRejectedValueOnce(new Error()).mockResolvedValueOnce(undefined);
  render(AboutScreen, { ...props, onUnlock });

  await tapBuildTime(7);
  let error = page.getByRole('alert');
  await expect.element(error).toHaveTextContent('Could not change developer mode.');

  await tapBuildTime(6);
  expect(onUnlock).toHaveBeenCalledOnce();
  await tapBuildTime(1);
  expect(onUnlock).toHaveBeenCalledTimes(2);
  await expect.element(error).not.toBeInTheDocument();
});
