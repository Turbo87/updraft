import type { ComponentProps } from 'svelte';

import { createRawSnippet } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { AAT_RULES, AAT_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  PADERBORN,
  taskFixture,
  waypointFeature,
} from './task.fixture';
import TaskSheet from './TaskSheet.svelte';

afterEach(() => applyLocaleSetting('en'));

const sheet = page.getByRole('region', { name: 'Task', exact: true });
const rows = sheet.getByRole('listitem');

async function renderSheet(props: Partial<ComponentProps<typeof TaskSheet>> = {}) {
  await render(TaskSheet, {
    ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
    waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
    distanceUnit: 'km',
    replaying: false,
    actions: createRawSnippet(() => ({ render: () => '<span>Actions</span>' })),
    size: 'full',
    onCoveredArea: () => {},
    onAdd: () => {},
    onTasks: () => {},
    onRules: () => {},
    onSelect: () => {},
    onNew: () => {},
    onClose: () => {},
    ...props,
  });
}

it('shows the legs between the points and the total distance', async () => {
  await renderSheet();

  await expect.element(sheet.getByText('480 km', { exact: true })).toBeVisible();
  await expect.element(rows.nth(0)).not.toHaveTextContent('%');
  await expect.element(rows.nth(1)).toHaveTextContent('185 km · 39 % · 087°');
  await expect.element(rows.nth(2)).toHaveTextContent('90 km · 19 % · 358°');
  await expect.element(rows.nth(3)).toHaveTextContent('205 km · 43 % · 243°');
});

it('shows the range of an AAT, which follows each edit', async () => {
  let fixture = taskFixture([AACHEN, MARBURG, AACHEN], { rules: AAT_RULES, zones: AAT_ZONES });
  await renderSheet(fixture);
  await expect.element(sheet.getByText('331–411 km', { exact: true })).toBeVisible();
  // The legs go through the center of the area.
  await expect.element(rows.nth(1)).toHaveTextContent('185 km · 50 % · 087°');

  let { taskEditor } = fixture;
  taskEditor.setZone(taskEditor.points[1], zoneFixture({ r1Meters: 10_000 }));
  await expect.element(sheet.getByText('351–391 km', { exact: true })).toBeVisible();
});

it('shows the shape instead of the title from the second point on', async () => {
  let heading = sheet.getByRole('heading', { level: 1 });
  let { taskEditor } = taskFixture([AACHEN]);
  await renderSheet({ taskEditor });
  await expect.element(heading).toHaveTextContent(/^Task$/);

  taskEditor.add(MARBURG);
  await expect.element(heading).toHaveTextContent(/^Goal flight$/);
  taskEditor.add(PADERBORN);
  await expect.element(heading).toHaveTextContent(/^1 turnpoint$/);
  taskEditor.setRuleSet('aat');
  await expect.element(heading).toHaveTextContent(/^1 area$/);
});

it('shows the name before the shape, or instead of the title', async () => {
  let heading = sheet.getByRole('heading', { level: 1 });
  let fixture = taskFixture([AACHEN], { name: 'Task A' });
  await renderSheet(fixture);
  await expect.element(heading).toHaveTextContent(/^Task A$/);
  fixture.taskEditor.add(MARBURG);
  await expect.element(heading).toHaveTextContent(/^Task A · Goal flight$/);
});

it('cuts a long name and keeps the height of the header and the shape', async () => {
  await withViewport(async () => {
    await page.viewport(360, 740);
    let heading = sheet.getByRole('heading', { level: 1 });
    await renderSheet({ size: 'half' });
    let height = heading.element().clientHeight;
    await cleanup();
    let name = 'Club championship 2026, day 3, alternative task B';
    await renderSheet({
      ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], { name }),
      size: 'half',
    });
    expect(heading.element().clientHeight).toBe(height);
    let shape = heading.getByText('Triangle').element().getBoundingClientRect();
    let close = sheet.getByRole('button', { name: 'Back to map' }).element();
    expect(shape.right).toBeLessThanOrEqual(close.getBoundingClientRect().left);
  });
});

it('shows only the shape while undo and redo need the space of the name', async () => {
  let heading = sheet.getByRole('heading', { level: 1 });
  let fixture = taskFixture([AACHEN, MARBURG], { name: 'Task A' });
  await renderSheet({ ...fixture, showsHistory: true });
  await expect.element(heading).toHaveTextContent(/^Task A · Goal flight$/);
  fixture.taskEditor.reverse();
  await expect.element(heading).toHaveTextContent(/^Goal flight$/);
  fixture.taskEditor.remove(fixture.taskEditor.points[0]);
  await expect.element(heading).toHaveTextContent(/^Task A$/);
});

it('shows the title and the shape in a replay, but no name', async () => {
  let heading = page.getByRole('heading', { level: 1 });
  let task = taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], { name: 'Task A' });
  await renderSheet({ ...task, replaying: true });
  await expect.element(heading).toHaveTextContent(/^Replay task · Triangle$/);
  await cleanup();
  await renderSheet({ ...taskFixture([AACHEN]), replaying: true });
  await expect.element(heading).toHaveTextContent(/^Replay task$/);
});

it('shows where a free point is', async () => {
  await renderSheet(taskFixture([AACHEN, FREE_POINT, AACHEN]));

  await expect.element(rows.nth(1)).toHaveTextContent('Free point');
  await expect.element(rows.nth(1).getByText('17 km · 323° from Marburg Schönstadt')).toBeVisible();
  await expect.element(rows.nth(1)).toHaveTextContent('Next · 10 km Keyhole');
});

it('uses the distance unit and the number format of the settings', async () => {
  applyLocaleSetting('de');
  let nearAachen = { ...MARBURG, latitudeDegrees: 50.9, longitudeDegrees: 6.186 };
  await renderSheet({ ...taskFixture([AACHEN, nearAachen]), distanceUnit: 'nm' });

  let german = page.getByRole('region', { name: 'Aufgabe', exact: true });
  await expect.element(german.getByText('4,6 nm', { exact: true })).toBeVisible();
  await expect.element(german.getByText('4,6 nm · 100 % · 000°')).toBeVisible();
  // The contest rules use only m and km.
  await expect.element(german.getByText('Linie 20 km')).toBeVisible();
});

it('shows no distance before the second point', async () => {
  await renderSheet(taskFixture([AACHEN]));

  await expect.element(rows).toHaveTextContent('Aachen Merzbrück');
  await expect.element(sheet).not.toHaveTextContent('%');
  await expect.element(sheet.getByText(/^[\d.]+ km$/)).not.toBeInTheDocument();
});

it('shows no share of the total when all points are at the same place', async () => {
  await renderSheet(taskFixture([AACHEN, AACHEN]));

  await expect.element(rows.nth(1)).toHaveTextContent('0.0 km · 0 %');
});

it('marks the next point and shows when the start and the finish were detected', async () => {
  let progress = {
    reached: 2,
    start: { unixMilliseconds: Date.UTC(2026, 5, 20, 10, 15, 7) },
    finish: { unixMilliseconds: Date.UTC(2026, 5, 20, 14, 2, 30) },
  };
  await renderSheet(taskFixture([AACHEN, MARBURG, PADERBORN], { target: 1, progress }));

  await expect
    .element(rows.nth(0))
    .toHaveTextContent('Start Aachen Merzbrück Line 20 km · 10:15:07 UTC');
  await expect
    .element(rows.nth(1))
    .toHaveTextContent('Turnpoint 1 Marburg Schönstadt Next · 10 km Keyhole');
  await expect
    .element(rows.nth(2))
    .toHaveTextContent('Finish Paderborn Haxterberg Cylinder 5 km · 14:02:30 UTC');
  await expect.element(sheet.getByText('Next')).toHaveLength(1);
});

it('shows the own zone of a point', async () => {
  let fixture = taskFixture([AACHEN, MARBURG, PADERBORN]);
  fixture.task.points[2].zone = zoneFixture();
  await renderSheet(fixture);

  await expect.element(rows.nth(1)).toHaveTextContent('Next · 10 km Keyhole');
  await expect.element(rows.nth(2)).toHaveTextContent('Paderborn Haxterberg Cylinder 500 m');
});

it('shows the rules above the points, also in an empty task', async () => {
  let rules = sheet.getByRole('button', { name: 'Rules' });
  let onRules = vi.fn();
  await renderSheet({ ...taskFixture([]), onRules });
  await expect.element(rules).toHaveTextContent('Rules Racing · DAeC SWO');
  await rules.click();
  expect(onRules).toHaveBeenCalledOnce();

  for (let [ruleSet, text] of [
    ['aat', 'AAT · 2:30 h'],
    ['dmst', 'Racing · DMSt'],
    ['fai', 'Racing · FAI'],
    ['grandPrix', 'Racing · Grand Prix'],
  ] as const) {
    await cleanup();
    await renderSheet(taskFixture([AACHEN], { rules: { ruleSet, minimumMinutes: 150 } }));
    await expect.element(rules).toHaveTextContent(`Rules ${text}`);
  }
});

it('tells that Updraft does not use the zones yet', async () => {
  let text = 'Updraft does not use the zones yet. A point counts within 500 m.';
  let note = sheet.getByText(text, { exact: true });
  await renderSheet(taskFixture([AACHEN]));
  await expect.element(note).toBeVisible();

  await cleanup();
  await renderSheet(taskFixture([AACHEN], { rules: AAT_RULES }));
  let aatText = `${text} Updraft also calculates no areas and times in flight yet.`;
  await expect.element(sheet.getByText(aatText, { exact: true })).toBeVisible();

  await cleanup();
  await renderSheet(taskFixture([]));
  await expect.element(note).not.toBeInTheDocument();
});

it('selects a point with a tap on its row', async () => {
  let onSelect = vi.fn();
  await renderSheet({ onSelect });

  await sheet.getByRole('button', { name: /Paderborn/ }).click();
  expect(onSelect).toHaveBeenCalledExactlyOnceWith(2);
});

describe('drag of a handle', () => {
  /** Returns the middle of the handle in this row, which counts from 0. */
  function handleAt(row: number): { handle: Element; x: number; y: number } {
    let handle = rows.nth(row).element().querySelector('.handle')!;
    let { left, top, width, height } = handle.getBoundingClientRect();
    return { handle, x: left + width / 2, y: top + height / 2 };
  }

  function pointer(type: string, target: EventTarget, y: number, pointerType = 'mouse') {
    let event = { pointerId: 1, pointerType, button: 0, clientY: y, bubbles: true };
    target.dispatchEvent(new PointerEvent(type, event));
  }

  function touchStart(target: Element, count: number): TouchEvent {
    let touches = Array.from(
      { length: count },
      (_, identifier) => new Touch({ identifier, target }),
    );
    let event = new TouchEvent('touchstart', { touches, bubbles: true, cancelable: true });
    target.dispatchEvent(event);
    return event;
  }

  /** Renders a task on a phone in portrait, and records its commands. */
  async function renderTask(
    run: (
      task: ReturnType<typeof taskFixture> & { ids: () => number[]; sent: () => number },
    ) => Promise<void>,
    {
      targets = [AACHEN, MARBURG, PADERBORN],
      ...props
    }: Partial<ComponentProps<typeof TaskSheet>> & { targets?: (typeof AACHEN)[] } = {},
  ) {
    await withViewport(async (root) => {
      await page.viewport(400, 800);
      root.style.setProperty('--duration-base', '0s');
      // The `resize` event comes after the new size, and it cancels a drag.
      await new Promise(requestAnimationFrame);
      let fixture = taskFixture(targets);
      let move = vi.spyOn(fixture.taskEditor, 'move');
      await renderSheet({ ...fixture, ...props });
      await expect.poll(() => sheet.element().getBoundingClientRect().height).toBeGreaterThan(400);
      let ids = () => fixture.taskEditor.points.map(({ id }) => id);
      await run({ ...fixture, ids, sent: () => move.mock.calls.length });
    });
  }

  it('changes the order, the roles, and the legs live, and the task after the drop', async () => {
    await renderTask(async ({ ids, sent }) => {
      let { handle, y } = handleAt(0);
      pointer('pointerdown', handle, y);
      pointer('pointermove', window, handleAt(2).y);
      await expect.poll(ids).toEqual([1, 2, 0]);
      await expect.element(rows.nth(2)).toHaveTextContent('205 km · 69 % · 243°');
      await expect.element(rows.nth(2)).toHaveTextContent('Finish Aachen Merzbrück');
      expect(sent()).toBe(0);

      pointer('pointerup', window, handleAt(2).y);
      expect(ids()).toEqual([1, 2, 0]);
      expect(sent()).toBe(1);
    });
  });

  it('keeps the row below the finger', async () => {
    await renderTask(async ({ ids }) => {
      let { handle, y } = handleAt(2);
      let target = handleAt(1).y + 5;
      pointer('pointerdown', handle, y);
      pointer('pointermove', window, target);
      await expect.poll(ids).toEqual([0, 2, 1]);
      await expect.poll(() => handleAt(1).y).toBeCloseTo(target, 0);
    });
  });

  it('sends nothing after a drop at the old place', async () => {
    await renderTask(async ({ ids, sent, taskEditor }) => {
      let { handle, y } = handleAt(0);
      pointer('pointerdown', handle, y);
      pointer('pointermove', window, handleAt(1).y);
      await expect.poll(ids).toEqual([1, 0, 2]);
      pointer('pointermove', window, y);
      await expect.poll(ids).toEqual([0, 1, 2]);
      pointer('pointerup', window, y);
      expect(taskEditor.previewing).toBe(false);
      expect(sent()).toBe(0);
    });
  });

  it('can drag a point back after the task was closed on the way', async () => {
    await renderTask(
      async ({ ids }) => {
        let { handle, y } = handleAt(3);
        pointer('pointerdown', handle, y);
        pointer('pointermove', window, handleAt(2).y);
        await expect.poll(ids).toEqual([0, 1, 3, 2]);
        pointer('pointermove', window, y);
        await expect.poll(ids).toEqual([0, 1, 2, 3]);
      },
      { targets: [AACHEN, MARBURG, AACHEN, PADERBORN] },
    );
  });

  it.each([
    ['a second finger', (handle: Element) => touchStart(handle, 2)],
    ['a rotation of the screen', () => window.dispatchEvent(new Event('resize'))],
    ['the loss of the focus', () => window.dispatchEvent(new Event('blur'))],
    ['a system gesture', () => pointer('pointercancel', window, 0, 'touch')],
  ])('is canceled by %s', async (_name, interrupt) => {
    await renderTask(async ({ ids, sent }) => {
      let { handle, y } = handleAt(0);
      let end = handleAt(2).y;
      pointer('pointerdown', handle, y, 'touch');
      touchStart(handle, 1);
      pointer('pointermove', window, end, 'touch');
      await expect.poll(ids).toEqual([1, 2, 0]);

      interrupt(handle);
      expect(ids()).toEqual([0, 1, 2]);
      pointer('pointermove', window, end, 'touch');
      pointer('pointerup', window, end, 'touch');
      expect(ids()).toEqual([0, 1, 2]);
      expect(sent()).toBe(0);
    });
  });

  it('is canceled when the editor drops its edits', async () => {
    await renderTask(async ({ ids, sent, taskEditor }) => {
      let { handle, y } = handleAt(0);
      let end = handleAt(2).y;
      pointer('pointerdown', handle, y);
      pointer('pointermove', window, end);
      await expect.poll(ids).toEqual([1, 2, 0]);
      taskEditor.changeMode({ replay: true });
      pointer('pointerup', window, end);
      expect(ids()).toEqual([0, 1, 2]);
      expect(sent()).toBe(0);
    });
  });

  it('does not open the details with a tap', async () => {
    let onSelect = vi.fn();
    await renderTask(
      async ({ sent }) => {
        await userEvent.click(handleAt(1).handle);
        expect(onSelect).not.toHaveBeenCalled();
        expect(sent()).toBe(0);
      },
      { onSelect },
    );
  });

  it('scrolls the list at its bottom edge and shows the dropped point in the full sheet', async () => {
    let targets = Array.from({ length: 12 }, (_, id) => ({ ...AACHEN, name: `Point ${id}` }));
    await renderTask(
      async ({ ids }) => {
        let height = () => sheet.element().getBoundingClientRect().height;
        await expect.poll(height).toBe(440);
        let { handle, y } = handleAt(0);
        pointer('pointerdown', handle, y);
        pointer('pointermove', window, 790);
        await expect.poll(() => ids().indexOf(0), { timeout: 10_000 }).toBe(11);
        expect(height()).toBe(440);
        pointer('pointerup', window, 790);
        await expect.poll(height).toBeGreaterThan(700);
        await expect.element(rows.nth(11)).toBeInViewport({ ratio: 1 });
      },
      { targets, size: 'half' },
    );
  });

  it('scrolls a scrolled list steadily at its top edge', async () => {
    let targets = Array.from({ length: 20 }, (_, id) => ({ ...AACHEN, name: `Point ${id}` }));
    await renderTask(
      async () => {
        let scroller = rows.nth(0).element().closest('ol')!.parentElement!;
        scroller.scrollTop = 860;
        await expect.poll(() => handleAt(12).y).toBeLessThan(400);
        let { handle, y } = handleAt(12);
        pointer('pointerdown', handle, y);
        pointer('pointermove', window, scroller.getBoundingClientRect().top);
        let steps: number[] = [];
        while (scroller.scrollTop > 300) {
          let before = scroller.scrollTop;
          await new Promise(requestAnimationFrame);
          steps.push(before - scroller.scrollTop);
        }
        // 400 pixels for each second in steps of up to 50 ms.
        expect(Math.max(...steps)).toBeLessThanOrEqual(21);
        pointer('pointerup', window, y);
      },
      { targets },
    );
  });

  it('keeps the order after a tap on the handle of a row that the edge of the list cuts', async () => {
    let name = 'Donaueschingen-Villingen Segelfluggelände Nord';
    let targets = Array.from({ length: 12 }, () => ({ ...AACHEN, name }));
    await renderTask(
      async ({ sent }) => {
        let row = rows.nth(5).element().querySelector('.row')!;
        let scroller = row.closest('ol')!.parentElement!;
        let visible = () =>
          row.getBoundingClientRect().bottom - scroller.getBoundingClientRect().top;
        await expect
          .poll(() => {
            scroller.scrollTop += visible() - 10;
            return visible();
          })
          .toBeCloseTo(10, 0);
        let { handle } = handleAt(5);
        let y = scroller.getBoundingClientRect().top + 5;
        pointer('pointerdown', handle, y);
        pointer('pointerup', window, y);
        expect(sent()).toBe(0);
      },
      { targets },
    );
  });

  it('scrolls back to the start of a canceled drag', async () => {
    let targets = Array.from({ length: 12 }, (_, id) => ({ ...AACHEN, name: `Point ${id}` }));
    await renderTask(
      async ({ ids }) => {
        let { handle, y } = handleAt(0);
        pointer('pointerdown', handle, y);
        pointer('pointermove', window, 790);
        await expect.poll(() => ids().indexOf(0), { timeout: 10_000 }).toBeGreaterThan(6);
        pointer('pointercancel', window, 790);
        await expect.poll(() => handleAt(0).y).toBeCloseTo(y, 0);
      },
      { targets, size: 'half' },
    );
  });

  it('shows the time of the start only at the point where Updraft detected it', async () => {
    await renderTask(async ({ ids }) => {
      await expect.element(rows.nth(0)).toHaveTextContent('10:15:00 UTC');
      let { handle, y } = handleAt(1);
      pointer('pointerdown', handle, y);
      pointer('pointermove', window, y - 80);
      await expect.poll(ids).toEqual([1, 0, 2]);
      await expect.element(sheet).not.toHaveTextContent('UTC');
    });
  });
});

it('has no handle in a task with one point', async () => {
  await renderSheet(taskFixture([AACHEN]));

  await expect.element(rows).toHaveLength(1);
  expect(rows.nth(0).element().querySelector('.handle')).toBeNull();
});

it('reverses the points with a button below the last one', async () => {
  await renderSheet(taskFixture([AACHEN, MARBURG, PADERBORN]));
  let reverse = sheet.getByRole('button', { name: 'Reverse' });

  await reverse.click();
  await expect.element(rows.nth(0)).toHaveTextContent('Start Paderborn Haxterberg');
  await expect.element(rows.nth(1)).toHaveTextContent('Turnpoint 1 Marburg Schönstadt');
  await expect.element(rows.nth(2)).toHaveTextContent('Finish Aachen Merzbrück');
});

it('opens the search with a button below the last point', async () => {
  let onAdd = vi.fn<() => void>();
  await renderSheet({ onAdd });

  await sheet.getByRole('button', { name: 'Add by name' }).click();
  expect(onAdd).toHaveBeenCalledOnce();
});

it('opens a new task with a button below the points', async () => {
  let onNew = vi.fn<() => void>();
  await renderSheet({ onNew });

  await sheet.getByRole('button', { name: 'New task' }).click();
  expect(onNew).toHaveBeenCalledOnce();
});

it('opens the list of tasks with a button in the header', async () => {
  let onTasks = vi.fn<() => void>();
  await renderSheet({ onTasks });

  await sheet.getByRole('button', { name: 'Tasks' }).click();
  expect(onTasks).toHaveBeenCalledOnce();
});

it('shows the distance range of an AAT in one line next to undo and redo', async () => {
  await withViewport(async () => {
    await page.viewport(360, 740);
    let fixture = taskFixture([AACHEN, MARBURG, AACHEN], { rules: AAT_RULES, zones: AAT_ZONES });
    fixture.taskEditor.reverse();
    await renderSheet({ ...fixture, showsHistory: true });

    await expect.element(sheet.getByRole('button', { name: 'Undo' })).toBeVisible();
    let text = sheet.getByText('331–411 km', { exact: true }).element();
    expect(text.clientHeight).toBeLessThan(
      1.5 * Number.parseFloat(getComputedStyle(text).lineHeight),
    );
  });
});

it('has no button for other tasks in a replay', async () => {
  await renderSheet({ replaying: true });

  let replay = page.getByRole('region', { name: 'Replay task', exact: true });
  await expect.element(replay.getByRole('button', { name: 'Reverse' })).toBeVisible();
  for (let name of ['Tasks', 'New task']) {
    await expect.element(replay.getByRole('button', { name })).not.toBeInTheDocument();
  }
});

it('has no button below an empty task', async () => {
  await renderSheet(taskFixture([]));

  await expect.element(sheet).toBeVisible();
  await expect.element(sheet.getByRole('button', { name: 'New task' })).not.toBeInTheDocument();
});

it('keeps the height of the header when the distance appears', async () => {
  let height = () =>
    sheet.getByRole('heading', { level: 1 }).element().closest('header')!.clientHeight;
  let { taskEditor } = taskFixture([AACHEN]);
  await renderSheet({ taskEditor });
  let before = height();

  taskEditor.add(MARBURG);
  await expect.element(sheet.getByText('185 km', { exact: true })).toBeVisible();
  expect(height()).toBe(before);
});

it('has only "New task" below a task with one point', async () => {
  await renderSheet(taskFixture([AACHEN]));

  await expect.element(sheet.getByRole('button', { name: 'New task' })).toBeVisible();
  for (let name of ['Add by name', 'Reverse']) {
    await expect.element(sheet.getByRole('button', { name })).not.toBeInTheDocument();
  }
});

it('shows a failure to load the waypoints with a retry', async () => {
  let onRetryWaypoints = vi.fn<() => void>();
  await renderSheet({ ...taskFixture([]), onRetryWaypoints });

  await expect.element(sheet.getByRole('alert')).toHaveTextContent('Could not load waypoints.');
  await sheet.getByRole('button', { name: 'Retry' }).click();
  expect(onRetryWaypoints).toHaveBeenCalledOnce();
});
