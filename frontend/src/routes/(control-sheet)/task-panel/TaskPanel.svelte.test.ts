import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { getLocale } from '#lib/paraglide/runtime.js';
import { localTime, publishedTaskFixture, taskValuesFixture } from '#lib/task/task.fixture.js';
import TaskPanel from './TaskPanel.svelte';

vi.mock(import('#lib/paraglide/runtime.js'), { spy: true });

let now = 0;

beforeEach(() => {
  now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
  return () => {
    vi.restoreAllMocks();
    vi.mocked(getLocale).mockReset();
  };
});

const sheet = page.getByRole('region', { name: 'Task' });
const previous = page.getByRole('button', { name: 'Previous point' });
const next = page.getByRole('button', { name: 'Next point' });

const START = localTime(13, 4, 27);
const FINISH = localTime(16, 58, 3);

function waypoint(name: string): NavigationTarget {
  return { type: 'waypoint', name, latitudeDegrees: 50, longitudeDegrees: 6, elevationMeters: 0 };
}

/** Returns a task with the point IDs 10 to 13 and this next point. */
function taskTo(target: number | null, values: Partial<PublishedTask> = {}): PublishedTask {
  let names = ['Merzbrück', 'Siegen', 'Trier', 'Merzbrück'];
  let points = names.map((name, index) => ({ id: 10 + index, target: waypoint(name) }));
  let progress = { reached: [null, null, null, null] };
  return publishedTaskFixture({ points, target, progress, ...values });
}

const VALUES = taskValuesFixture({
  distanceMeters: 381_400,
  remainingDistance: { meters: 236_200, stale: false },
  lastStart: START,
});

/** Renders the panel and waits for the tap lock to end. */
async function renderPanel(task: PublishedTask, values: TaskValues = VALUES) {
  let actions = {
    onSelect: vi.fn().mockResolvedValue(true),
    onFly: vi.fn().mockResolvedValue(true),
    onEdit: vi.fn(),
  };
  let { rerender } = await render(TaskPanel, {
    task,
    values,
    distanceUnit: 'km',
    guiding: true,
    onCoveredArea: () => {},
    onClose: () => {},
    ...actions,
  });
  now += 600;
  return { ...actions, rerender };
}

/** Loads the fonts of the panel, because a fallback font has another width. */
async function loadFonts() {
  let fonts = ['600 15px Barlow', '700 22px Barlow', '700 26px "Barlow Semi Condensed"'];
  await Promise.all(fonts.map((font) => document.fonts.load(font)));
}

function tap(button: typeof next) {
  (button.element() as HTMLButtonElement).click();
}

/** Returns the names and the values of the panel in their order. */
function shownValues() {
  let texts = [...sheet.element().querySelectorAll('dt, dd')].map((it) =>
    it.textContent.trim().replace(/\s+/g, ' '),
  );
  return texts.flatMap((text, index) => (index % 2 ? [] : [[text, texts[index + 1]]]));
}

it('shows the last start and the task distance before the start', async () => {
  let { rerender } = await renderPanel(taskTo(10));
  await expect.element(sheet).toHaveTextContent('Next: Start Merzbrück');
  expect(shownValues()).toEqual([
    ['Last start', '1:04:27 PM'],
    ['Task distance', '381 km'],
  ]);

  await rerender({ values: { ...VALUES, lastStart: null } });
  expect(shownValues()[0]).toEqual(['Last start', '–']);
});

it('shows the remaining distance and the start on the task', async () => {
  let { rerender } = await renderPanel(taskTo(12));
  await expect.element(sheet).toHaveTextContent('Next: Turnpoint 2 Trier');
  expect(shownValues()).toEqual([
    ['Remaining', '236 km'],
    ['Start', '1:04:27 PM'],
  ]);
  await expect.element(page.getByText('236')).not.toHaveClass('stale');

  let remainingDistance = { meters: 236_200, stale: true };
  await rerender({ values: { ...VALUES, remainingDistance, lastStart: null } });
  expect(shownValues()).toEqual([
    ['Remaining', '236 km'],
    ['Start', 'No start'],
  ]);
  await expect.element(page.getByText('236')).toHaveClass('stale');

  await rerender({ values: { ...VALUES, remainingDistance: null } });
  expect(shownValues()[0]).toEqual(['Remaining', '–']);
});

it('shows the times and the task distance after the finish', async () => {
  let progress = { reached: [START, null, START, FINISH] };
  await renderPanel(taskTo(null, { progress }), { ...VALUES, remainingDistance: null });
  await expect.element(sheet).toHaveTextContent('Task finished');
  expect(shownValues()).toEqual([
    ['Start', '1:04:27 PM'],
    ['Finish', '4:58:03 PM'],
    ['Task distance', '381 km'],
  ]);
});

it('shows the times also when the finish is still the next point', async () => {
  // The pilot selected the finish too late, or again for the guidance to the airfield.
  let progress = { reached: [START, null, null, FINISH] };
  let { rerender } = await renderPanel(taskTo(13, { progress }));
  await expect.element(sheet).toHaveTextContent('Next: Finish Merzbrück');
  expect(shownValues().map(([name]) => name)).toEqual(['Start', 'Finish', 'Task distance']);

  await rerender({ task: taskTo(12, { progress }) });
  expect(shownValues().map(([name]) => name)).toEqual(['Remaining', 'Start']);
});

it('shows no distances for an AAT', async () => {
  let values = taskValuesFixture({ lastStart: START });
  let { rerender } = await renderPanel(taskTo(10), values);
  expect(shownValues()).toEqual([['Last start', '1:04:27 PM']]);
  await rerender({ task: taskTo(12) });
  expect(shownValues()).toEqual([['Start', '1:04:27 PM']]);
});

it('shows no values and no next point with fewer than two points', async () => {
  let points = [{ id: 10, target: waypoint('Merzbrück') }];
  await renderPanel(publishedTaskFixture({ points }), taskValuesFixture());
  await expect.element(page.getByRole('heading', { name: 'Task' })).toBeVisible();
  expect(shownValues()).toEqual([]);
  await expect.element(previous).toBeDisabled();
  await expect.element(next).toBeDisabled();
});

it('goes to the previous and to the next point', async () => {
  let { onSelect } = await renderPanel(taskTo(12));
  tap(previous);
  now += 600;
  tap(next);
  expect(onSelect.mock.calls).toEqual([[11], [13]]);
});

it('has no arrow before the start and after the finish', async () => {
  let { onSelect, rerender } = await renderPanel(taskTo(10));
  await expect.element(previous).toBeDisabled();
  await expect.element(next).toBeEnabled();
  await rerender({ task: taskTo(13) });
  await expect.element(previous).toBeEnabled();
  await expect.element(next).toBeDisabled();

  // After the finish, the previous point is the finish.
  await rerender({ task: taskTo(null) });
  await expect.element(next).toBeDisabled();
  now += 600;
  tap(previous);
  expect(onSelect.mock.calls).toEqual([[13]]);
});

it('ignores taps on an arrow for 600 ms after it opens and after each tap', async () => {
  let { onSelect } = await renderPanel(taskTo(11));
  now -= 1;
  tap(next);
  expect(onSelect).not.toHaveBeenCalled();
  now += 1;
  tap(next);
  now += 599;
  tap(next);
  expect(onSelect).toHaveBeenCalledOnce();
  now += 1;
  tap(next);
  expect(onSelect).toHaveBeenCalledTimes(2);
});

it('ignores taps for 600 ms after the glider reaches the next point', async () => {
  let { onSelect, rerender } = await renderPanel(taskTo(11));
  await rerender({ task: taskTo(12) });
  now += 599;
  tap(next);
  expect(onSelect).not.toHaveBeenCalled();
  // A new time of a reached point does not change the next point.
  await rerender({ task: taskTo(12, { progress: { reached: [START, null, null, null] } }) });
  now += 1;
  tap(next);
  expect(onSelect).toHaveBeenCalledExactlyOnceWith(13);
});

it('ignores an early tap that a slow phone handles late', async () => {
  let { onSelect } = await renderPanel(taskTo(11));
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now - 1);
  tap(next);
  expect(onSelect).not.toHaveBeenCalled();
});

it('ignores the arrows while it is disabled', async () => {
  let { rerender } = await renderPanel(taskTo(11));
  await rerender({ disabled: true });
  await expect.element(previous).toBeDisabled();
  await expect.element(next).toBeDisabled();
});

it('returns to the task only while Updraft does not guide along it', async () => {
  let { onFly, rerender } = await renderPanel(taskTo(11));
  let fly = page.getByRole('button', { name: 'Fly task' });
  await expect.element(fly).not.toBeInTheDocument();
  await rerender({ guiding: false });
  await fly.click();
  expect(onFly).toHaveBeenCalledOnce();
  await rerender({ task: taskTo(null) });
  await expect.element(fly).not.toBeInTheDocument();
});

it('shows an error until the next tap', async () => {
  let { onFly, onSelect, rerender } = await renderPanel(taskTo(11));
  await rerender({ guiding: false });
  let alert = page.getByRole('alert');
  onSelect.mockRejectedValueOnce(new Error('Unknown task point'));
  tap(next);
  await expect.element(alert).toHaveTextContent('The task change failed or was not saved.');
  now += 600;
  tap(next);
  await expect.element(alert).not.toBeInTheDocument();

  onFly.mockResolvedValueOnce(false);
  await page.getByRole('button', { name: 'Fly task' }).click();
  await expect.element(alert).toHaveTextContent('the choice could not be saved');
});

it('opens the editor', async () => {
  let { onEdit } = await renderPanel(taskTo(11));
  await page.getByRole('button', { name: 'Edit task' }).click();
  expect(onEdit).toHaveBeenCalledOnce();
});

it('shows two times and a distance in one row in the side panel of a small phone', async () => {
  await page.viewport(740, 360);
  vi.mocked(getLocale).mockReturnValue('de');
  let progress = { reached: [START, null, START, FINISH] };
  await renderPanel(taskTo(null, { progress }));
  await loadFonts();
  let names = [...page.getByRole('region').element().querySelectorAll('dt')];
  expect(names.map((it) => it.textContent)).toEqual(['Start', 'Ziel', 'Aufgabe']);
  expect(new Set(names.map((it) => it.getBoundingClientRect().top)).size).toBe(1);
});

it('fits on a narrow phone, also with large text', async () => {
  await page.viewport(360, 740);
  let { rerender } = await renderPanel(taskTo(12));
  await rerender({ guiding: false });
  await loadFonts();
  for (let fontSize of ['100%', '200%']) {
    document.documentElement.style.fontSize = fontSize;
    for (let element of sheet.element().querySelectorAll('header, dl, .actions, button')) {
      expect(element.scrollWidth, `${element.className} ${fontSize}`).toBeLessThanOrEqual(
        element.clientWidth,
      );
    }
  }
  document.documentElement.style.fontSize = '';
});
