import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import ReplayBar from './ReplayBar.svelte';

/** 2026-07-04T12:39:32Z */
const status: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 1_783_168_772_000,
  playback: 'playing',
  speed: 1,
};

function setup(overrides: Partial<ReplayStatus> = {}) {
  let props = {
    status: { ...status, ...overrides },
    onPlayingChange: vi.fn(),
    onStop: vi.fn(),
    onCoverChange: vi.fn(),
  };
  return { props, view: render(ReplayBar, props) };
}

it('pauses, plays, and stops the replay', async () => {
  let { props, view } = setup();

  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  expect(props.onPlayingChange).toHaveBeenLastCalledWith(false);

  await (await view).rerender({ status: { ...status, playback: 'paused' } });
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  expect(props.onPlayingChange).toHaveBeenLastCalledWith(true);

  await page.getByRole('button', { name: 'Stop replay' }).click();
  expect(props.onStop).toHaveBeenCalledOnce();
});

it('does not play again at the end of the file', async () => {
  setup({ playback: 'ended' });

  await expect.element(page.getByRole('button', { name: 'Play', exact: true })).toBeDisabled();
  await expect.element(page.getByText('End of file', { exact: true })).toBeVisible();
});

it('collapses to a badge with the clock and frees the space for other controls', async () => {
  let { props } = setup({ playback: 'paused' });
  let tag = page.getByRole('button', { name: 'Replay, 12:39:32' });
  await expect.element(tag).toHaveAttribute('aria-expanded', 'true');
  // The card slides in, and a position during the animation is not the final one.
  await Promise.all(document.getAnimations().map(({ finished }) => finished));
  let before = tag.element().getBoundingClientRect();
  expect(props.onCoverChange.mock.lastCall![0]).toBeGreaterThan(0);

  await tag.click();

  await expect.element(tag).toHaveAttribute('aria-expanded', 'false');
  await expect
    .element(page.getByRole('button', { name: 'Play', exact: true }))
    .not.toBeInTheDocument();
  let after = tag.element().getBoundingClientRect();
  expect([after.left, after.bottom]).toEqual([before.left, before.bottom]);
  await vi.waitFor(() => expect(props.onCoverChange).toHaveBeenLastCalledWith(0));
});
