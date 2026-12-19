import type { ReplayProfile } from '#lib/client/index.js';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { replayProfileFixture } from './profile.fixture';
import ReplayBar from './ReplayBar.svelte';

const PROFILE = replayProfileFixture();
/** 2026-07-04T12:39:32Z */
const status: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 1_783_168_772_000,
  seekTarget: null,
  playback: 'playing',
  speed: 1,
};

beforeEach(() => page.viewport(360, 640));

function setup(overrides: Partial<ReplayStatus> = {}, profile: ReplayProfile | null = PROFILE) {
  let props = {
    status: { ...status, ...overrides },
    profile,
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
  await expect.element(page.getByRole('button', { name: 'Next fix' })).toBeDisabled();
  await expect.element(page.getByRole('button', { name: 'Speed, 1×' })).toBeVisible();
});

it.each([
  ['before the first fix', status.unixMilliseconds + 1, true],
  ['from the first fix on', status.unixMilliseconds, false],
  ['in a file without a position', null, true],
])('tells whether the replay has a position %s', async (_, firstFix, visible) => {
  setup({}, { ...PROFILE, firstFix });
  let notice = page.getByText('No position yet');
  await expect.element(page.getByText('12:39:32')).toBeVisible();
  expect(notice.elements()).toHaveLength(visible ? 1 : 0);

  await page.getByRole('button', { name: /^Replay, 12:39:32/ }).click();
  expect(notice.elements()).toHaveLength(visible ? 1 : 0);
});

it('marks the clock on the altitude graph', async () => {
  let { view } = setup({ unixMilliseconds: PROFILE.start });
  let { container } = await view;
  let mark = () => container.querySelector('.mark')!.getBoundingClientRect();
  let graph = container.querySelector('.graph')!.getBoundingClientRect();
  let center = (box: DOMRect) => box.left + box.width / 2;
  await vi.waitFor(() => expect(center(mark())).toBeCloseTo(graph.left + 14));

  await (await view).rerender({ status: { ...status, unixMilliseconds: PROFILE.end } });

  expect(center(mark())).toBeCloseTo(graph.right - 14);
});

it('controls the replay and shows its end without a profile', async () => {
  let { props, view } = setup({}, null);
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  expect(props.onPlayingChange).toHaveBeenCalledOnce();

  await (await view).rerender({ status: { ...status, playback: 'ended' } });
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

it.each([360, 780])(
  'shows the speeds over the graph at %i px and keeps the size',
  async (width) => {
    await page.viewport(width, 640);
    let { container } = await setup().view;
    let card = page.getByRole('region', { name: 'Replay' }).element();
    let before = card.getBoundingClientRect();

    await page.getByRole('button', { name: 'Speed, 1×' }).click();

    let after = card.getBoundingClientRect();
    expect([after.width, after.height]).toEqual([before.width, before.height]);
    let speeds = container.querySelector('.speeds')!.getBoundingClientRect();
    let graph = container.querySelector('.graph')!.getBoundingClientRect();
    expect(speeds.left).toBeLessThanOrEqual(graph.left);
    expect(speeds.right).toBeGreaterThanOrEqual(graph.right);
    let buttons = page.getByRole('group', { name: 'Speed' }).getByRole('button').elements();
    let boxes = buttons.map((button) => button.getBoundingClientRect());
    for (let [index, { right }] of boxes.entries()) {
      expect(right).toBeLessThanOrEqual(boxes[index + 1]?.left ?? speeds.right);
    }
  },
);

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
