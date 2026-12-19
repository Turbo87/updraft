import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import ReplayBar from './ReplayBar.svelte';

/** 2026-07-04T12:39:32Z */
const status: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 1_783_168_772_000,
  playback: 'playing',
  speed: 1,
};

beforeEach(() => page.viewport(360, 640));

function setup(overrides: Partial<ReplayStatus> = {}) {
  let props = {
    status: { ...status, ...overrides },
    onPlayingChange: vi.fn(),
    onStep: vi.fn(),
    onSpeedChange: vi.fn(),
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

it('offers a single step only during a pause', async () => {
  let { props, view } = setup();
  let step = page.getByRole('button', { name: 'Next fix' });
  await expect.element(step).toBeDisabled();

  await (await view).rerender({ status: { ...status, playback: 'paused' } });
  await step.click();
  expect(props.onStep).toHaveBeenCalledOnce();
});

it('changes the speed and returns the focus to its button', async () => {
  let { props } = setup({ speed: 10 });
  let button = page.getByRole('button', { name: 'Speed, 10×' });
  let speeds = page.getByRole('group', { name: 'Speed' }).getByRole('button');
  await button.click();
  await expect
    .element(page.getByRole('button', { name: '10×', exact: true }))
    .toHaveAttribute('aria-pressed', 'true');
  expect(speeds.elements().map((it) => it.textContent.trim())).toEqual([
    '1×',
    '2×',
    '5×',
    '10×',
    '20×',
    '50×',
  ]);

  await page.getByRole('button', { name: '50×', exact: true }).click();

  expect(props.onSpeedChange).toHaveBeenCalledExactlyOnceWith(50);
  await expect.element(speeds.first()).not.toBeInTheDocument();
  await expect.element(button).toHaveFocus();
});

it.each([
  { width: 360, layout: 'in a row above the buttons' },
  { width: 780, layout: 'in place of the step and speed buttons' },
])('shows the speeds inside the card, $layout, at $width px', async ({ width }) => {
  await page.viewport(width, 640);
  setup();
  let card = page.getByRole('region', { name: 'Replay' });
  let box = (name: string) =>
    card.getByRole('button', { name, exact: true }).element().getBoundingClientRect();
  let wide = width === 780;

  await page.getByRole('button', { name: 'Speed, 1×' }).click();

  let outer = card.element().getBoundingClientRect();
  for (let speed of ['1×', '50×']) {
    let { left, top, right } = box(speed);
    expect([left > outer.left, right < outer.right, top > outer.top]).toEqual([true, true, true]);
    expect(top === box('Pause').top).toBe(wide);
  }
  expect(card.getByRole('button', { name: 'Next fix' }).elements()).toHaveLength(wide ? 0 : 1);
});

it('closes the speeds with Escape and with a tap beside the bar', async () => {
  let { props } = setup();
  let button = page.getByRole('button', { name: 'Speed, 1×' });

  for (let close of [
    () => userEvent.keyboard('{Escape}'),
    () =>
      document.elementFromPoint(5, 5)!.dispatchEvent(new MouseEvent('click', { bubbles: true })),
  ]) {
    await button.click();
    await expect.element(button).toHaveAttribute('aria-expanded', 'true');
    await close();
    await expect.element(button).toHaveAttribute('aria-expanded', 'false');
  }
  expect(props.onSpeedChange).not.toHaveBeenCalled();
});

it('closes the speeds at the end of the file', async () => {
  let { view } = setup();
  await page.getByRole('button', { name: 'Speed, 1×' }).click();
  let speeds = page.getByRole('group', { name: 'Speed' });
  await expect.element(speeds).toBeVisible();

  await (await view).rerender({ status: { ...status, playback: 'ended' } });
  await expect.element(speeds).not.toBeInTheDocument();
});

it.each([320, 360])(
  'shows all controls in one row on a map with a width of %i px',
  async (width) => {
    await page.viewport(width, 640);
    setup();
    await expect.element(page.getByRole('button', { name: 'Stop replay' })).toBeVisible();

    let buttons = page.getByRole('region', { name: 'Replay' }).getByRole('button').elements();
    let tops = buttons.map((button) => button.getBoundingClientRect().top);
    expect(tops).toEqual(Array(5).fill(tops[0]));
  },
);

it('shows the speed or the pause on the collapsed badge', async () => {
  let { view } = setup({ speed: 20 });
  let tag = page.getByRole('button', { name: 'Replay, 12:39:32' });
  await tag.click();
  await expect.element(tag).toHaveTextContent('20×');

  await (await view).rerender({ status: { ...status, speed: 20, playback: 'paused' } });
  await expect.element(tag).not.toHaveTextContent('20×');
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
