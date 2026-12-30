import type { ComponentProps } from 'svelte';
import type { TaskRules } from '#lib/protocol/generated/TaskRules.js';

import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { AAT_RULES, RACING_RULES } from '#lib/task/zones.fixture.js';
import RulesSheet from './RulesSheet.svelte';
import { AACHEN, MARBURG, taskFixture } from './task.fixture';

afterEach(() => applyLocaleSetting('en'));

async function renderSheet(
  rules: TaskRules,
  props: Partial<ComponentProps<typeof RulesSheet>> = {},
) {
  let { taskEditor } = taskFixture([AACHEN, MARBURG], { rules });
  let callbacks = { onCoveredArea: () => {}, onBack: vi.fn(), onClose: vi.fn() };
  let defaults = { taskEditor, altitudeUnit: 'm', speedUnit: 'km/h', size: 'full' } as const;
  await render(RulesSheet, { ...defaults, ...callbacks, ...props });
  return { taskEditor, ...callbacks };
}

let radio = (name: string) => page.getByRole('radio', { name });
/** Selects a type. Its input is not visible, so a click on it is not possible. */
let selectType = (name: string) => page.getByText(name, { exact: true }).click();
let time = page.getByRole('textbox', { name: 'Minimum time' });

it('selects the type and the default zones', async () => {
  let { taskEditor } = await renderSheet({ ruleSet: 'racing', minimumMinutes: 150 });

  await expect.element(radio('Racing')).toBeChecked();
  await expect.element(radio('DAeC SWO')).toBeChecked();
  await expect.element(time).not.toBeInTheDocument();
  for (let [name, ruleSet] of [
    ['DMSt', 'dmst'],
    ['FAI', 'fai'],
    ['Grand Prix', 'grandPrix'],
  ]) {
    await radio(name).click();
    expect(taskEditor.rules.ruleSet).toBe(ruleSet);
    await expect.element(radio(name)).toBeChecked();
    await expect.element(radio('Racing')).toBeChecked();
  }

  await selectType('AAT');
  expect(taskEditor.rules).toEqual({ ruleSet: 'aat', minimumMinutes: 150 });
  await expect.element(radio('DMSt')).not.toBeInTheDocument();
  await expect.element(time).toHaveValue('2:30');
  await selectType('Racing');
  expect(taskEditor.rules.ruleSet).toBe('racing');
});

it('changes the minimum time to the next 15 minutes', async () => {
  let { taskEditor } = await renderSheet({ ruleSet: 'aat', minimumMinutes: 40 });
  let less = page.getByRole('button', { name: 'Decrease Minimum time by 15 min' });
  let more = page.getByRole('button', { name: 'Increase Minimum time by 15 min' });

  await less.click();
  await expect.element(time).toHaveValue('0:30');
  await less.click();
  expect(taskEditor.rules.minimumMinutes).toBe(15);
  await expect.element(less).toBeDisabled();
  taskEditor.setMinimumMinutes(710);
  await more.click();
  await expect.element(time).toHaveValue('12:00');
  await expect.element(more).toBeDisabled();
});

it('saves a typed minimum time and rejects one outside of the limits', async () => {
  let { taskEditor } = await renderSheet({ ruleSet: 'aat', minimumMinutes: 180 });

  await time.fill('230');
  await userEvent.keyboard('{Enter}');
  await expect.element(time).toHaveValue('2:30');
  expect(taskEditor.rules.minimumMinutes).toBe(150);

  await time.fill('13');
  await userEvent.keyboard('{Enter}');
  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Enter a time from 0:15 to 12:00');
  expect(taskEditor.rules.minimumMinutes).toBe(150);
  await page.getByRole('button', { name: 'Increase Minimum time by 15 min' }).click();
  await expect.element(time).toHaveValue('2:45');
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
});

it('saves and removes the minimum finish height of each type', async () => {
  let height = page.getByRole('textbox', { name: 'Min. finish height' });
  for (let rules of [RACING_RULES, AAT_RULES]) {
    let { taskEditor } = await renderSheet(rules, { size: 'half' });
    await expect.element(height).toHaveValue('');
    await height.fill('550');
    await userEvent.keyboard('{Enter}');
    expect(taskEditor.rules).toEqual({ ...rules, minimumFinishHeightMeters: 550 });
    await expect.element(height).toHaveValue('550');

    await height.fill('');
    await userEvent.keyboard('{Enter}');
    expect(taskEditor.rules).toEqual(rules);
    cleanup();
  }
});

it('saves the limits of the start for each type', async () => {
  let height = page.getByRole('textbox', { name: 'Max. start height' });
  let speed = page.getByRole('textbox', { name: 'Max. start speed' });
  for (let rules of [RACING_RULES, AAT_RULES]) {
    let { taskEditor } = await renderSheet(rules);
    await expect.element(height).toHaveValue('');
    await expect.element(speed).toHaveValue('');
    await height.fill('1500');
    await userEvent.keyboard('{Enter}');
    expect(taskEditor.rules).toEqual({ ...rules, maximumStartHeightMeters: 1500 });
    await speed.fill('170');
    await userEvent.keyboard('{Enter}');
    expect(taskEditor.rules.maximumStartSpeedMetersPerSecond).toBeCloseTo(47.222, 3);
    await expect.element(speed).toHaveValue('170');
    cleanup();
  }
});

it('uses the speed unit for the maximum speed at the start and its limits', async () => {
  let { taskEditor } = await renderSheet(RACING_RULES, { speedUnit: 'kt' });
  let speed = page.getByRole('textbox', { name: 'Max. start speed' });

  for (let invalid of ['194.4', '-1']) {
    await speed.fill(invalid);
    await userEvent.keyboard('{Enter}');
    let error = page.getByRole('alert');
    await expect.element(error).toHaveTextContent('Enter a speed from 0 to 194 kt');
  }
  await speed.fill('91.8');
  await userEvent.keyboard('{Enter}');
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  await expect.element(speed).toHaveValue('91.8');
  expect(taskEditor.rules.maximumStartSpeedMetersPerSecond).toBeCloseTo(47.226, 3);
});

it('uses the altitude unit for the minimum finish height and its limits', async () => {
  let { taskEditor } = await renderSheet(RACING_RULES, { altitudeUnit: 'ft' });
  let height = page.getByRole('textbox', { name: 'Min. finish height' });
  let meters = () => taskEditor.rules.minimumFinishHeightMeters;

  await height.fill('1800');
  await userEvent.keyboard('{Enter}');
  expect(meters()).toBeCloseTo(548.64, 6);
  await expect.element(height).toHaveValue('1800');

  for (let invalid of ['16405', '-1', 'abc']) {
    await height.fill(invalid);
    await userEvent.keyboard('{Enter}');
    let error = page.getByRole('alert');
    await expect.element(error).toHaveTextContent('Enter a height from 0 to 16404 ft');
    expect(meters()).toBeCloseTo(548.64, 6);
  }
  await height.fill('16404');
  await userEvent.keyboard('{Enter}');
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  expect(meters()).toBeCloseTo(5000, 0);
});

it('breaks a long German name before its text field on a very narrow screen', async () => {
  await page.viewport(320, 640);
  applyLocaleSetting('de');
  await renderSheet(RACING_RULES);
  let fonts = ['600 18px Barlow', '700 18px Barlow'];
  await Promise.all(fonts.map((font) => document.fonts.load(font)));
  // The text field has a hidden label with the same text.
  let name = page.getByText('Max. Abfluggeschwindigkeit').first().element();
  expect(name.scrollWidth).toBeLessThanOrEqual(name.clientWidth);
});

it('shows a failed change and the buttons for undo and redo', async () => {
  let onSave = vi.fn();
  let rules = { ruleSet: 'racing', minimumMinutes: 180 } as const;
  let { onBack, onClose } = await renderSheet(rules, { onSave, showsHistory: true });

  await page.getByRole('button', { name: 'Retry' }).click();
  expect(onSave).toHaveBeenCalledOnce();
  await expect.element(page.getByRole('button', { name: 'Undo' })).not.toBeInTheDocument();
  await radio('DMSt').click();
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect.element(radio('DAeC SWO')).toBeChecked();

  await page.getByRole('button', { name: 'Back', exact: true }).click();
  expect(onBack).toHaveBeenCalledOnce();
  await page.getByRole('button', { name: 'Back to map' }).click();
  expect(onClose).toHaveBeenCalledOnce();
});

it('is in the language of the settings', async () => {
  applyLocaleSetting('de');
  await renderSheet({ ruleSet: 'racing', minimumMinutes: 180 });

  await expect.element(page.getByRole('heading')).toHaveTextContent('Regeln');
  await expect.element(page.getByText('Standardzonen')).toBeVisible();
  for (let name of ['Max. Abflughöhe', 'Max. Abfluggeschwindigkeit', 'Min. Ankunftshöhe']) {
    await expect.element(page.getByRole('textbox', { name })).toBeVisible();
  }
});
