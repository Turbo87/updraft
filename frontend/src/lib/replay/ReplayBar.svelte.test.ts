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
  seek: null,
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
    onSeek: vi.fn(),
    altitudeUnit: 'm' as const,
    hasEngine: true,
    removedEngineRuns: [],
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

it('shows the engine runs of the complete file without the removed ones', async () => {
  let minutes = (value: number) => PROFILE.start + value * 60_000;
  let engineRuns = [
    { id: 1, start: minutes(60), stop: minutes(90) },
    { id: 2, start: minutes(240), stop: minutes(241) },
  ];
  let { view } = setup({}, { ...PROFILE, engineRuns });
  let { container, rerender } = await view;
  let graph = container.querySelector('.graph')!.getBoundingClientRect();
  let perMinute = (graph.width - 28) / 300;
  let runs = (part: string) =>
    [...container.querySelectorAll(`.${part} .engine`)].map((run) => {
      let { left, width } = run.getBoundingClientRect();
      return { center: left + width / 2 - graph.left - 14, width };
    });

  for (let part of ['played', 'ahead']) {
    await vi.waitFor(() => expect(runs(part)).toHaveLength(2));
    let [long, short] = runs(part);
    expect(long.center).toBeCloseTo(75 * perMinute);
    expect(long.width).toBeCloseTo(30 * perMinute);
    // The exact width of 1 px would be hard to see.
    expect(short.center).toBeCloseTo(240.5 * perMinute);
    expect(short.width).toBeCloseTo(3);
  }

  // The other run in the list is from another recording in the same file.
  await rerender({ removedEngineRuns: [1, 3] });
  expect(runs('played').map(({ center }) => center)).toEqual([expect.closeTo(240.5 * perMinute)]);

  await rerender({ hasEngine: false });
  expect(container.querySelectorAll('.engine')).toHaveLength(0);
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
  await expect.poll(() => props.onCoverChange).toHaveBeenLastCalledWith(0);
});

/** The times at the ends of the graph, in pixels from its sides. */
const INSET = 14;

/**
 * Returns a function that sends pointer events to the graph. `x` is the share of the flight, and `y`
 * is the distance below the graph in pixels.
 */
function finger(graph: Element) {
  // A synthetic pointer cannot be captured.
  vi.spyOn(graph, 'setPointerCapture').mockImplementation(() => {});
  let { left, width, bottom } = graph.getBoundingClientRect();
  return (type: string, x: number, y = -20) => {
    let clientX = left + INSET + x * (width - 2 * INSET);
    let options = { pointerId: 1, clientX, clientY: bottom + y, bubbles: true };
    graph.dispatchEvent(new PointerEvent(type, options));
  };
}

const at = (share: number) => Math.round(PROFILE.start + share * (PROFILE.end - PROFILE.start));
/** The text of a time in the preview, for example `11:34:00`. */
const text = (time: number) => new Date(time).toISOString().slice(11, 19);

it('shows the time and the altitude at the finger and seeks after the release', async () => {
  let { props } = setup();
  let graph = page.getByRole('slider', { name: 'Replay position' });
  await expect.element(graph).toHaveAttribute('aria-valuetext', '12:39:32 UTC');
  let touch = finger(graph.element());

  touch('pointerdown', 0.1);
  touch('pointermove', 0.3);

  let card = page.getByRole('region', { name: 'Replay' });
  await expect.element(card.getByText(text(at(0.3)))).toBeVisible();
  await expect.element(card.getByText('1650 m')).toBeVisible();
  await expect.element(card.getByText('12:39:32')).toBeInTheDocument();
  expect(props.onSeek).not.toHaveBeenCalled();

  touch('pointerup', 0.3);
  expect(props.onSeek).toHaveBeenCalledExactlyOnceWith(at(0.3));
});

it('does not seek after an interrupted drag', async () => {
  let { props } = setup();
  let graph = page.getByRole('slider', { name: 'Replay position' });
  await expect.element(graph).toBeVisible();
  let touch = finger(graph.element());

  touch('pointerdown', 0.3);
  touch('pointercancel', 0.3);
  touch('pointerup', 0.3);

  expect(props.onSeek).not.toHaveBeenCalled();
  await expect.element(page.getByText(text(at(0.3)))).not.toBeInTheDocument();
});

it.each([
  { width: 360, zoomed: 20, hint: 'Slide up to zoom out' },
  { width: 780, zoomed: -80, hint: 'Down to zoom out' },
])('zooms in 10 times beside the graph at $width px', async ({ width, zoomed, hint }) => {
  await page.viewport(width, 640);
  let { props } = setup();
  let graph = page.getByRole('slider', { name: 'Replay position' });
  await expect.element(graph).toBeVisible();
  let touch = finger(graph.element());

  touch('pointerdown', 0.5);
  touch('pointermove', 0.5, zoomed);
  await expect.element(page.getByText(hint)).toBeInTheDocument();
  await expect.element(page.getByText(text(at(0.5)))).toBeVisible();

  touch('pointermove', 0.7, zoomed);
  touch('pointerup', 0.7, zoomed);
  expect(props.onSeek.mock.lastCall![0]).toBeCloseTo(at(0.52), -1);

  touch('pointerdown', 0.5);
  touch('pointermove', 0.5, zoomed);
  touch('pointermove', 0.7, -24);
  touch('pointerup', 0.7, -24);
  expect(props.onSeek).toHaveBeenLastCalledWith(at(0.7));
});

it('moves the replay with the keys from the target of a running seek', async () => {
  let { props, view } = setup();
  let graph = page.getByRole('slider', { name: 'Replay position' });
  (graph.element() as HTMLElement).focus();

  await userEvent.keyboard('{ArrowRight}{ArrowRight}{PageUp}');
  let { unixMilliseconds } = status;
  let seeks = [10_000, 20_000, 320_000].map((it) => [unixMilliseconds + it]);
  expect(props.onSeek.mock.calls).toEqual(seeks);

  let seek = { target: unixMilliseconds + 320_000, percent: 0 };
  await (await view).rerender({ status: { ...status, seek } });
  await userEvent.keyboard('{ArrowRight}');
  expect(props.onSeek).toHaveBeenLastCalledWith(unixMilliseconds + 330_000);
  await userEvent.keyboard('{End}{ArrowRight}');
  expect(props.onSeek).toHaveBeenLastCalledWith(PROFILE.end);
  await userEvent.keyboard('{Home}');
  expect(props.onSeek).toHaveBeenLastCalledWith(PROFILE.start);
});

it('shows the target and the old clock during a seek from the end of the file', async () => {
  let { props, view } = setup({ playback: 'ended' });
  let target = { ...status, playback: 'paused' as const, seek: { target: at(0.5), percent: 0 } };

  await (await view).rerender({ status: target });

  await expect.element(page.getByText('Going to')).toBeVisible();
  await expect.element(page.getByText(text(at(0.5)))).toBeVisible();
  await expect.element(page.getByText('12:39:32')).toBeVisible();
  await expect.element(page.getByText('End of file')).not.toBeInTheDocument();
  await expect.element(page.getByRole('button', { name: 'Next fix' })).toBeDisabled();
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  expect(props.onPlayingChange).toHaveBeenCalledExactlyOnceWith(true);

  let finished = { ...target, seek: null, unixMilliseconds: at(0.5) };
  await (await view).rerender({ status: finished });
  await expect.element(page.getByText('Going to')).not.toBeInTheDocument();
});

it('shows the progress of a seek only when it takes longer', async () => {
  let { view } = setup();
  let seek = { target: at(0.5), percent: 10 };
  await (await view).rerender({ status: { ...status, seek } });
  let bar = page.getByRole('progressbar', { includeHidden: true });
  await expect.element(bar).not.toBeVisible();

  await expect.element(bar).toBeVisible();
  await (await view).rerender({ status: { ...status, seek: { ...seek, percent: 60 } } });
  await expect.element(bar).toHaveAttribute('aria-valuenow', '60');

  await (await view).rerender({ status });
  await expect.element(bar).not.toBeInTheDocument();
});

it('shows a running seek on the collapsed badge', async () => {
  let { view } = setup();
  let tag = page.getByRole('button', { name: /^Replay, 12:39:32/ });
  await tag.click();
  await expect.element(tag).toHaveTextContent('1×');
  let seek = { target: at(0.5), percent: 10 };
  await (await view).rerender({ status: { ...status, seek } });

  await expect.element(tag).toHaveAccessibleName(/Going to 12:34:00/);
  await expect.element(tag).not.toHaveTextContent('1×');

  await (await view).rerender({ status });
  await expect.element(tag).toHaveTextContent('1×');
});

it('keeps the new target while a status of the previous seek arrives', async () => {
  let { view } = setup();
  let graph = page.getByRole('slider', { name: 'Replay position' });
  await expect.element(graph).toBeVisible();
  let touch = finger(graph.element());
  touch('pointerdown', 0.3);
  touch('pointerup', 0.3);

  let previous = { target: at(0.5), percent: 40 };
  await (await view).rerender({ status: { ...status, seek: previous } });

  await expect.element(page.getByText(text(at(0.3)))).toBeVisible();
});
