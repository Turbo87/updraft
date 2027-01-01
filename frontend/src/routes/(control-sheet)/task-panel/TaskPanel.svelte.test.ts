import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { getLocale } from '#lib/paraglide/runtime.js';
import {
  localTime,
  publishedTaskFixture,
  taskTimingFixture,
  taskValuesFixture,
} from '#lib/task/task.fixture.js';
import { AAT_RULES, AAT_ZONES, RACING_RULES } from '#lib/task/zones.fixture.js';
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
  arrival: { marginMeters: -5_640, stale: false },
  predictedFinish: { time: localTime(16, 12, 59), durationSeconds: 11_312, stale: false },
  lastStart: START,
  timing: taskTimingFixture({
    elapsedSeconds: 5_279,
    speedMetersPerSecond: 27.5,
    lastHourSpeedMetersPerSecond: 28.9,
  }),
});
const FINISHED: TaskValues = {
  ...VALUES,
  remainingDistance: null,
  arrival: null,
  predictedFinish: null,
  timing: taskTimingFixture({ elapsedSeconds: 14_016, speedMetersPerSecond: 27.2 }),
};

/** Renders the panel and waits for the tap lock to end. */
async function renderPanel(task: PublishedTask, values: TaskValues = VALUES) {
  let actions = {
    onSelect: vi.fn().mockResolvedValue(true),
    onFly: vi.fn().mockResolvedValue(true),
    onEdit: vi.fn(),
    onMoveTarget: vi.fn(),
  };
  let { rerender } = await render(TaskPanel, {
    task,
    values,
    distanceUnit: 'km',
    altitudeUnit: 'm',
    speedUnit: 'km/h',
    altitude: { altitudeMslMeters: 1412, stale: false },
    gps: { groundSpeedMetersPerSecond: 118 / 3.6, stale: false },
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

/** Returns the names and the values of the panel in their order, without a warning below a value. */
function shownValues() {
  let texts = [...sheet.element().querySelectorAll('dt, dt + dd')].map((it) =>
    it.textContent.trim().replace(/\s+/g, ' '),
  );
  return texts.flatMap((text, index) => (index % 2 ? [] : [[text, texts[index + 1]]]));
}

/** Returns the line below a value, such as a limit or a warning. */
function lineBelow(name: string) {
  let value = page.getByText(name, { exact: true }).element().parentElement!;
  return page.elementLocator(value.querySelector('dd + dd')!);
}

/** Returns the values that have the color of a stale value. */
function staleValues() {
  let stale = [...sheet.element().querySelectorAll('dd.stale')];
  return stale.map((it) => it.textContent.trim().replace(/\s+/g, ' '));
}

/** Returns the lines in the caution color. */
function cautions() {
  let lines = [...sheet.element().querySelectorAll('dd.caution')];
  return lines.map((it) => it.textContent.replace(/\s+/g, ' '));
}

it('shows the last start and the task distance before the start', async () => {
  let { rerender } = await renderPanel(taskTo(10));
  await expect.element(sheet).toHaveTextContent('Next: Start Merzbrück');
  expect(shownValues()).toEqual([
    ['Last start', '1:04:27 PM'],
    ['Task distance', '381 km'],
    ['Finish', '4:12 PM'],
  ]);

  await rerender({ values: { ...VALUES, lastStart: null } });
  expect(shownValues()[0]).toEqual(['Last start', '–']);
});

it('shows the height and the ground speed next to their limits before the start', async () => {
  let rules = {
    ...RACING_RULES,
    maximumStartHeightMeters: 1500,
    maximumStartSpeedMetersPerSecond: 170 / 3.6,
  };
  let { rerender } = await renderPanel(taskTo(10, { rules }));
  expect(shownValues()).toEqual([
    ['Last start', '1:04:27 PM'],
    ['Altitude', '1412 m'],
    ['Ground speed', '118 km/h'],
    ['Task distance', '381 km'],
    ['Finish', '4:12 PM'],
  ]);
  await expect.element(lineBelow('Altitude')).toHaveTextContent(/^max\. 1500 m$/);
  await expect.element(lineBelow('Ground speed')).toHaveTextContent(/^max\. 170 km\/h$/);
  expect(cautions()).toEqual([]);

  await rerender({ altitude: { altitudeMslMeters: 1501, stale: false } });
  expect(cautions()).toEqual(['max. 1500 m']);
  await rerender({
    altitude: { altitudeMslMeters: 1500, stale: true },
    gps: { groundSpeedMetersPerSecond: 48, stale: true },
  });
  expect(cautions()).toEqual(['max. 170 km/h']);
  expect(staleValues()).toEqual(['1500 m', '173 km/h']);

  await rerender({ altitudeUnit: 'ft', speedUnit: 'kt', altitude: null, gps: null });
  expect(shownValues().slice(1, 3)).toEqual([
    ['Altitude', '–'],
    ['Ground speed', '–'],
  ]);
  await expect.element(lineBelow('Altitude')).toHaveTextContent(/^max\. 4921 ft$/);
  await expect.element(lineBelow('Ground speed')).toHaveTextContent(/^max\. 91\.8 kt$/);

  // The limits have no effect after the start.
  await rerender({ task: taskTo(12, { rules }) });
  expect(shownValues().map(([name]) => name)).not.toContain('Ground speed');
});

it('hides a value without a limit before the start', async () => {
  let rules = { ...RACING_RULES, maximumStartSpeedMetersPerSecond: 47 };
  await renderPanel(taskTo(10, { rules }));
  expect(shownValues().map(([name]) => name)).toEqual([
    'Last start',
    'Ground speed',
    'Task distance',
    'Finish',
  ]);
});

it('shows the values from the remaining distance to the predicted finish on the task', async () => {
  let { rerender } = await renderPanel(taskTo(12));
  await expect.element(sheet).toHaveTextContent('Next: Turnpoint 2 Trier');
  let values = [
    ['Remaining', '236 km'],
    ['Arrival', '−5640 m'],
    ['Task speed', '99 km/h'],
    ['Last 60 min', '104 km/h'],
    ['Since start', '1:27'],
    ['Finish', '4:12 PM'],
  ];
  expect(shownValues()).toEqual(values);
  expect(staleValues()).toEqual([]);

  await rerender({
    values: {
      ...VALUES,
      remainingDistance: { meters: 236_200, stale: true },
      arrival: { marginMeters: -5_640, stale: true },
      predictedFinish: { ...VALUES.predictedFinish!, stale: true },
      timing: { ...VALUES.timing!, stale: true },
    },
  });
  expect(shownValues()).toEqual(values);
  expect(staleValues()).toEqual(['236 km', '−5640 m', '99 km/h', '104 km/h', '1:27', '4:12 PM']);

  await rerender({ speedUnit: 'kt', altitudeUnit: 'ft' });
  expect(shownValues()[1]).toEqual(['Arrival', '−18504 ft']);
  expect(shownValues()[2]).toEqual(['Task speed', '53 kt']);
  expect(shownValues()[3]).toEqual(['Last 60 min', '56 kt']);

  // The altitude can become stale before the position.
  let arrival = { marginMeters: 320, stale: true };
  await rerender({ altitudeUnit: 'm', values: { ...VALUES, arrival } });
  expect(shownValues()[1]).toEqual(['Arrival', '+320 m']);
  expect(staleValues()).toEqual(['+320 m']);
});

it('shows a dash for each missing value on the task', async () => {
  let timing = taskTimingFixture({ elapsedSeconds: 200 });
  let { rerender } = await renderPanel(taskTo(12), {
    ...VALUES,
    arrival: null,
    predictedFinish: null,
    timing,
  });
  expect(shownValues()).toEqual([
    ['Remaining', '236 km'],
    ['Arrival', '–'],
    ['Task speed', '–'],
    ['Last 60 min', '–'],
    ['Since start', '0:03'],
    ['Finish', '–'],
  ]);

  // There is no position, for example after a restart.
  await rerender({
    values: taskValuesFixture({ distanceMeters: 381_400, lastStart: START }),
  });
  expect(shownValues()).toEqual([
    ['Remaining', '–'],
    ['Arrival', '–'],
    ['Task speed', '–'],
    ['Last 60 min', '–'],
    ['Since start', '–'],
    ['Finish', '–'],
  ]);

  await rerender({ values: { ...VALUES, lastStart: null, timing: null } });
  expect(shownValues()).toEqual([
    ['Remaining', '236 km'],
    ['Arrival', '−5640 m'],
    ['Task speed', '–'],
    ['Last 60 min', '–'],
    ['Since start', 'No start'],
    ['Finish', '4:12 PM'],
  ]);
});

it('shows the result after the finish', async () => {
  let progress = { reached: [START, START, START, FINISH] };
  let { rerender } = await renderPanel(taskTo(null, { progress }), FINISHED);
  await expect.element(sheet).toHaveTextContent('Task finished');
  expect(shownValues()).toEqual([
    ['Task speed', '98 km/h'],
    ['Duration', '3:53:36'],
    ['Start', '1:04:27 PM'],
    ['Finish', '4:58:03 PM'],
    ['Task distance', '381 km'],
  ]);

  let withoutStart = { reached: [null, START, START, FINISH] };
  let values = { ...FINISHED, lastStart: null, timing: null };
  await rerender({ task: taskTo(null, { progress: withoutStart }), values });
  expect(shownValues()).toEqual([
    ['Task speed', '–'],
    ['Duration', '–'],
    ['Start', 'No start'],
    ['Finish', '4:58:03 PM'],
    ['Task distance', '381 km'],
  ]);
});

it('warns below the finish time when the glider was too low', async () => {
  let values = { ...FINISHED, belowMinimumFinishHeightMeters: 30.48 };
  let progress = { reached: [START, START, START, FINISH] };
  let { rerender } = await renderPanel(taskTo(null, { progress }), values);
  let finish = page.getByText('Finish', { exact: true }).element().parentElement;
  let warning = page.getByText('too low');
  await expect.element(warning).toHaveTextContent(/^30 m too low$/);
  expect(finish).toContainElement(warning.element() as HTMLElement);
  await rerender({ altitudeUnit: 'ft' });
  await expect.element(warning).toHaveTextContent(/^100 ft too low$/);

  await rerender({ values: FINISHED });
  await expect.element(warning).not.toBeInTheDocument();
  // The pilot goes back to an earlier point.
  await rerender({ values: { ...VALUES, belowMinimumFinishHeightMeters: 30 }, task: taskTo(12) });
  await expect.element(warning).not.toBeInTheDocument();
});

it('shows the problems of the start in each phase', async () => {
  let problems = {
    aboveMaximumStartHeightMeters: 30,
    aboveMaximumStartSpeedMetersPerSecond: 12 / 3.6,
  };
  let below = (name: string) => {
    let value = page.getByText(name, { exact: true }).element().parentElement!;
    return [...value.querySelectorAll('dd.caution')].map((it) => it.textContent);
  };
  let expected = ['30\u00a0m too high', '12\u00a0km/h too fast'];
  let { rerender } = await renderPanel(taskTo(10), { ...VALUES, ...problems });
  expect(below('Last start')).toEqual(expected);
  await rerender({ task: taskTo(12) });
  expect(below('Since start')).toEqual(expected);
  await rerender({ task: taskTo(12, { rules: AAT_RULES }) });
  expect(below('Time left')).toEqual(expected);
  let progress = { reached: [START, START, START, FINISH] };
  let values = { ...FINISHED, ...problems, aboveMaximumStartHeightMeters: null };
  await rerender({ task: taskTo(null, { progress }), values });
  expect(below('Start')).toEqual(expected.slice(1));
  expect(cautions()).toHaveLength(1);

  await rerender({ values: FINISHED });
  expect(cautions()).toEqual([]);
});

it('shows the skipped points only after the finish', async () => {
  let notReached = page.getByText('Not reached');
  let progress = { reached: [START, null, null, FINISH] };
  let { rerender } = await renderPanel(taskTo(null, { progress }), FINISHED);
  await expect.element(notReached).toHaveTextContent('Not reached: 1 · Siegen, 2 · Trier');

  // The start has a text of its own.
  await rerender({ task: taskTo(null, { progress: { reached: [null, START, null, FINISH] } }) });
  await expect.element(notReached).toHaveTextContent(/^Not reached: 2 · Trier$/);

  await rerender({ task: taskTo(12, { progress: { reached: [START, null, null, null] } }) });
  await expect.element(notReached).not.toBeInTheDocument();
  await rerender({ task: taskTo(null, { progress: { reached: [START, START, START, FINISH] } }) });
  await expect.element(notReached).not.toBeInTheDocument();
});

it('shows the result also when the finish is still the next point', async () => {
  // The pilot selected the finish too late, or again for the guidance to the airfield.
  let progress = { reached: [START, null, START, FINISH] };
  let { rerender } = await renderPanel(taskTo(13, { progress }), FINISHED);
  await expect.element(sheet).toHaveTextContent('Next: Finish Merzbrück');
  await expect.element(sheet).toHaveTextContent('Not reached: 1 · Siegen');
  let names = ['Task speed', 'Duration', 'Start', 'Finish', 'Task distance'];
  expect(shownValues().map(([name]) => name)).toEqual(names);

  await rerender({ task: taskTo(12, { progress }), values: VALUES });
  names = ['Remaining', 'Arrival', 'Task speed', 'Last 60 min', 'Since start', 'Finish'];
  expect(shownValues().map(([name]) => name)).toEqual(names);
});

it('shows the plan of an AAT before the start', async () => {
  let task = taskTo(10, { rules: { ...AAT_RULES, maximumStartHeightMeters: 1500 } });
  await renderPanel(task, { ...VALUES, timing: null });
  expect(shownValues()).toEqual([
    ['Minimum time', '3:00'],
    ['Task distance', '381 km'],
    ['Required', '127 km/h'],
    ['Last start', '1:04:27 PM'],
    ['Altitude', '1412 m'],
    ['Finish', '4:12 PM'],
  ]);
});

it('shows the range of an AAT below the task distance and the required speed', async () => {
  // The center of the area is 111 km from the start and from the finish. The area has a radius of 20 km, and the
  // way ends 5 km before the center of the finish.
  let points = [50, 51, 50].map((latitudeDegrees, id) => ({
    id,
    target: { ...waypoint(`Point ${id}`), latitudeDegrees },
  }));
  let aat = publishedTaskFixture({ points, target: 0, rules: AAT_RULES, zones: AAT_ZONES });
  let linesBelow = (name: string) => {
    let value = page.getByText(name, { exact: true }).element().parentElement!;
    return [...value.querySelectorAll('dd.line')].map((it) => it.textContent);
  };
  let { rerender } = await renderPanel(aat, { ...VALUES, distanceMeters: 217_460, timing: null });
  expect(shownValues().slice(1, 3)).toEqual([
    ['Task distance', '217 km'],
    ['Required', '72 km/h'],
  ]);
  expect(linesBelow('Task distance')).toEqual(['177–257']);
  expect(linesBelow('Required')).toEqual(['59–86']);
  expect(cautions()).toEqual([]);

  // The longest way needs more than 999 km/h.
  await rerender({ task: { ...aat, rules: { ...AAT_RULES, minimumMinutes: 15 } } });
  expect(linesBelow('Task distance')).toEqual(['177–257']);
  expect(linesBelow('Required')).toEqual([]);
  await rerender({ speedUnit: 'kt', distanceUnit: 'nm' });
  expect(linesBelow('Task distance')).toEqual(['96–139']);
  expect(linesBelow('Required')).toEqual(['383–556']);

  // Without an area, both ends of the range are the same.
  await rerender({ task: { ...aat, points: points.slice(0, 2) } });
  expect(linesBelow('Task distance')).toEqual([]);
  expect(linesBelow('Required')).toEqual([]);
  await rerender({ task: { ...aat, rules: RACING_RULES } });
  expect(linesBelow('Task distance')).toEqual([]);
  await rerender({ task: { ...aat, target: 1 }, values: VALUES });
  expect(linesBelow('Required')).toEqual([]);
});

it('shows the time left, the values for the rest, and the speeds of an AAT', async () => {
  let { rerender } = await renderPanel(taskTo(12, { rules: AAT_RULES }));
  await expect.element(sheet).toHaveTextContent('Next: Area 2 Trier');
  let valuesWith = (requiredSpeed: string, speeds = ['99 km/h', '104 km/h']) => [
    ['Remaining', '236 km'],
    ['Required', requiredSpeed],
    ['Task speed', speeds[0]],
    ['Last 60 min', speeds[1]],
    ['Arrival', '−5640 m'],
    ['Finish', '4:12 PM'],
  ];
  expect(shownValues()).toEqual([['Time left', '1:33'], ...valuesWith('154 km/h')]);
  let timing = { ...VALUES.timing!, elapsedSeconds: 10_800 };
  await rerender({ values: { ...VALUES, timing } });
  expect(shownValues()).toEqual([['Minimum time', '+0:00'], ...valuesWith('–')]);
  await rerender({
    values: {
      ...VALUES,
      remainingDistance: { meters: 236_200, stale: true },
      arrival: { marginMeters: -5_640, stale: true },
      predictedFinish: { ...VALUES.predictedFinish!, stale: true },
      timing: { ...timing, elapsedSeconds: 11_520, stale: true },
    },
  });
  expect(shownValues()).toEqual([['Minimum time', '+0:12'], ...valuesWith('–')]);
  let stale = ['+0:12', '236 km', '–', '99 km/h', '104 km/h', '−5640 m', '4:12 PM'];
  expect(staleValues()).toEqual(stale);
  expect(cautions()).toEqual([]);

  await rerender({ values: { ...VALUES, lastStart: null, timing: null } });
  expect(shownValues()).toEqual([['Time left', 'No start'], ...valuesWith('–', ['–', '–'])]);
  // There is no position, for example after a restart.
  await rerender({ values: taskValuesFixture({ distanceMeters: 381_400, lastStart: START }) });
  expect(shownValues()).toEqual([
    ['Time left', '–'],
    ['Remaining', '–'],
    ['Required', '–'],
    ['Task speed', '–'],
    ['Last 60 min', '–'],
    ['Arrival', '–'],
    ['Finish', '–'],
  ]);
});

it('shows the difference from the minimum time below the predicted finish of an AAT', async () => {
  let differences = () => {
    let value = page.getByText('Finish', { exact: true }).element().parentElement!;
    return [...value.querySelectorAll('dd.line')].map((it) => it.textContent);
  };
  let valuesWith = (durationSeconds: number | null): TaskValues => ({
    ...VALUES,
    predictedFinish: { ...VALUES.predictedFinish!, durationSeconds },
  });
  let { rerender } = await renderPanel(taskTo(12, { rules: AAT_RULES }));
  expect(differences()).toEqual(['+0:08']);
  await rerender({ values: valuesWith(10_170) });
  expect(differences()).toEqual(['−0:10']);
  expect(cautions()).toEqual([]);
  await rerender({ task: taskTo(10, { rules: AAT_RULES }) });
  expect(differences()).toEqual(['−0:10']);

  // The task has no start.
  await rerender({ task: taskTo(12, { rules: AAT_RULES }), values: valuesWith(null) });
  expect(differences()).toEqual([]);
  // A racing task has no minimum time.
  await rerender({ task: taskTo(12), values: VALUES });
  expect(differences()).toEqual([]);
});

it('shows the result after the finish of an AAT, with a warning about an early one', async () => {
  let result = { progress: { reached: [START, START, START, FINISH] } };
  let task = taskTo(null, { ...result, rules: AAT_RULES });
  let valuesAfter = (elapsedSeconds: number): TaskValues => ({
    ...FINISHED,
    timing: taskTimingFixture({ elapsedSeconds, speedMetersPerSecond: 27.2 }),
  });
  let { rerender } = await renderPanel(task, valuesAfter(10_441));
  expect(shownValues()).toEqual([
    ['Task speed', '98 km/h'],
    ['Duration', '2:54:01'],
    ['Start', '1:04:27 PM'],
    ['Finish', '4:58:03 PM'],
    ['Task distance', '381 km'],
  ]);
  await expect.element(lineBelow('Duration')).toHaveTextContent(/^0:06 too early$/);
  expect(cautions()).toEqual(['0:06 too early']);

  await rerender({ values: valuesAfter(10_800) });
  expect(cautions()).toEqual([]);
  await rerender({ values: { ...FINISHED, lastStart: null, timing: null } });
  expect(shownValues().slice(0, 2)).toEqual([
    ['Task speed', '–'],
    ['Duration', '–'],
  ]);
  expect(cautions()).toEqual([]);
  // A racing task has no minimum time.
  await rerender({ task: taskTo(null, result), values: valuesAfter(10_441) });
  expect(cautions()).toEqual([]);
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

it('offers to move the target of the next area only while Updraft guides to the task', async () => {
  let aat = (target: number | null) => taskTo(target, { rules: AAT_RULES });
  let { onMoveTarget, rerender } = await renderPanel(aat(10));
  let button = page.getByRole('button', { name: 'Move target' });
  // Before the start, the first area is the next one.
  await button.click();
  await rerender({ task: aat(12) });
  await button.click();
  expect(onMoveTarget.mock.calls).toEqual([[11], [12]]);

  for (let task of [aat(13), aat(null), taskTo(12)]) {
    await rerender({ task });
    await expect.element(button).not.toBeInTheDocument();
  }
  await rerender({ task: aat(12), guiding: false });
  await expect.element(button).not.toBeInTheDocument();
  await rerender({ task: { ...aat(12), points: aat(12).points.slice(2) }, guiding: true });
  await expect.element(button).not.toBeInTheDocument();
});

it('shows the result in two rows in the side panel of a small phone', async () => {
  await page.viewport(740, 360);
  vi.mocked(getLocale).mockReturnValue('de');
  let progress = { reached: [START, null, START, FINISH] };
  await renderPanel(taskTo(null, { progress }), FINISHED);
  await loadFonts();
  let names = [...page.getByRole('region').element().querySelectorAll('dt')];
  let expected = ['Schnitt', 'Zeit', 'Start', 'Ziel', 'Aufgabe'];
  expect(names.map((it) => it.textContent)).toEqual(expected);
  let rows = names.map((it) => it.getBoundingClientRect().top);
  expect(new Set(rows).size).toBe(2);
});

it('shows a very low arrival height in two rows on a narrow phone', async () => {
  await page.viewport(360, 740);
  vi.mocked(getLocale).mockReturnValue('de');
  let arrival = { marginMeters: -11_720, stale: false };
  let { rerender } = await renderPanel(taskTo(12), { ...VALUES, arrival });
  await rerender({ altitudeUnit: 'ft' });
  await loadFonts();
  let sheet = page.getByRole('region');
  await expect.element(sheet).toHaveTextContent('Ankunft −38451 ft');
  let names = [...sheet.element().querySelectorAll('dt')];
  let rows = names.map((it) => it.getBoundingClientRect().top);
  expect(new Set(rows).size).toBe(2);
});

it('fits on a narrow phone, also with large text', async () => {
  await page.viewport(360, 740);
  vi.mocked(getLocale).mockReturnValue('de');
  let { rerender } = await renderPanel(taskTo(12));
  await loadFonts();
  let sheet = page.getByRole('region');
  // Only one of the buttons "Fly task" and "Move target" can show.
  for (let props of [
    { guiding: false },
    { guiding: true, task: taskTo(12, { rules: AAT_RULES }) },
  ]) {
    await rerender(props);
    for (let fontSize of ['100%', '200%']) {
      document.documentElement.style.fontSize = fontSize;
      for (let element of sheet.element().querySelectorAll('header, dl, .actions, button')) {
        expect(element.scrollWidth, `${element.className} ${fontSize}`).toBeLessThanOrEqual(
          element.clientWidth,
        );
      }
    }
  }
  document.documentElement.style.fontSize = '';
});
