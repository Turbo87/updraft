import type { ComponentProps } from 'svelte';
import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { DAEC_KEYHOLE, RACING_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';
import ZoneSheet from './ZoneSheet.svelte';

afterEach(() => applyLocaleSetting('en'));

const AREA = zoneFixture({ r1Meters: 20_000 });
const SECTOR = zoneFixture({ r1Meters: 20_000, a1Degrees: 45 });

type Options = {
  /** The index of the point. */
  index?: number;
  /** The own zone of the point. */
  zone?: Zone;
  ruleSet?: RuleSet;
};

/** Shows the page for a point of a triangle, by default for its first turnpoint. */
async function renderZone(
  { index = 1, zone, ruleSet = 'racing' }: Options = {},
  props: Partial<ComponentProps<typeof ZoneSheet>> = {},
) {
  let zones = ruleSet === 'aat' ? { ...RACING_ZONES, turnpoint: AREA } : RACING_ZONES;
  let { task, taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], {
    rules: { ruleSet, minimumMinutes: 180 },
    zones,
  });
  task.points[index].zone = zone;
  let callbacks = { onCoveredArea: () => {}, onBack: vi.fn(), onClose: vi.fn() };
  await render(ZoneSheet, {
    id: index,
    zones,
    taskEditor,
    size: 'full',
    onFocus: () => {},
    onReset: () => taskEditor.setZone(task.points[index], undefined),
    ...callbacks,
    ...props,
  });
  return { ownZone: () => taskEditor.points[index].zone, taskEditor, ...callbacks };
}

const heading = page.getByRole('heading');
let types = () =>
  page
    .getByRole('group', { name: 'Type' })
    .getByRole('radio')
    .elements()
    .map((radio) => radio.getAttribute('value'));
let radio = (name: string) => page.getByRole('radio', { name, exact: true });
/** Selects an option. Its input is not visible, so a click on it is not possible. */
let select = (name: string, group = 'Type') =>
  page.getByRole('group', { name: group }).getByText(name, { exact: true }).last().click();
/** The accessible name of a field also has its unit and its error. */
let field = (name: string) => page.getByRole('textbox', { name: new RegExp(`^${name} (km|°)`) });
let less = (name: string) => page.getByRole('button', { name: `Decrease ${name}`, exact: true });
let more = (name: string) => page.getByRole('button', { name: `Increase ${name}`, exact: true });
let fields = () =>
  page
    .getByRole('textbox')
    .elements()
    .map((input) => [
      input.closest('label')!.querySelector('.sr-only')!.textContent,
      (input as HTMLInputElement).value,
    ]);
async function type(name: string, text: string) {
  await field(name).fill(text);
  await userEvent.keyboard('{Enter}');
}

it('starts each type with a usual zone and keeps the values in "Custom"', async () => {
  let { ownZone } = await renderZone();

  await expect.element(heading).toHaveTextContent('Marburg Schönstadt');
  await expect.element(page.getByText('10 km Keyhole')).toBeVisible();
  expect(types()).toEqual(['cylinder', 'keyhole', 'custom']);
  await expect.element(radio('Keyhole')).toBeChecked();
  expect(fields()).toEqual([
    ['Radius', '10'],
    ['Inner cylinder', '0.5'],
  ]);

  await select('Cylinder');
  expect(ownZone()).toEqual(zoneFixture());
  await expect.element(page.getByText('Cylinder 500 m')).toBeVisible();
  expect(fields()).toEqual([['Radius', '0.5']]);

  await select('Keyhole');
  expect(ownZone()).toEqual(DAEC_KEYHOLE);
  await select('Custom');
  expect(ownZone()).toEqual(DAEC_KEYHOLE);
  // The values are those of a keyhole, but the pilot wants to change all of them.
  await expect.element(radio('Custom')).toBeChecked();
  expect(fields()).toEqual([
    ['Outer radius', '10'],
    ['Outer angle', '90'],
    ['Inner radius', '0.5'],
    ['Inner angle', '360'],
  ]);
  await select('Keyhole');
  await expect.element(radio('Keyhole')).toBeChecked();
});

it('starts with the zone of the rules when they give this type', async () => {
  let { ownZone } = await renderZone({ index: 0, zone: zoneFixture() });
  await select('Line');
  expect(ownZone()).toEqual(RACING_ZONES.start);
  await expect.element(page.getByText('10 km to each side')).toBeVisible();
});

it('changes a value to the next usual one, and types each other value', async () => {
  let { ownZone } = await renderZone({ zone: zoneFixture({ r1Meters: 1_609 }) });

  await expect.element(field('Radius')).toHaveValue('1.609');
  await less('Radius').click();
  await less('Radius').click();
  expect(ownZone()).toEqual(zoneFixture());
  await expect.element(less('Radius')).toBeDisabled();
  await type('Radius', '0,1');
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 100 }));
  await type('Radius', '200');
  await expect.element(more('Radius')).toBeDisabled();
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 200_000 }));

  for (let invalid of ['0.099', '200.1', '', 'x']) {
    await type('Radius', invalid);
    let error = page.getByRole('alert');
    await expect.element(error).toHaveTextContent('Enter a number from 0.1 to 200.');
    expect(ownZone()).toEqual(zoneFixture({ r1Meters: 200_000 }));
  }
});

it('changes the complete length of a line', async () => {
  let { ownZone } = await renderZone({ index: 0 });
  await less('Length').click();
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 7_500, line: true }));
  await type('Length', '100');
  expect(ownZone()?.r1Meters).toBe(50_000);
  await expect.element(more('Length')).toBeDisabled();
  await type('Length', '100.1');
  await expect.element(page.getByRole('alert')).toHaveTextContent('from 0.1 to 100');
});

it('keeps the inner radius below the outer one', async () => {
  let { ownZone } = await renderZone({ zone: { ...DAEC_KEYHOLE, r1Meters: 3_000 } });

  await more('Inner cylinder').click();
  await more('Inner cylinder').click();
  expect(ownZone()?.r2Meters).toBe(2_000);
  await expect.element(more('Inner cylinder')).toBeDisabled();
  await expect.element(less('Radius')).toBeDisabled();
  await type('Inner cylinder', '3');
  await expect.element(page.getByRole('alert')).toHaveTextContent('from 0.1 to 2.999');
  await type('Radius', '2');
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, r1Meters: 3_000, r2Meters: 2_000 });
});

it('removes the outer limit of a keyhole and adds it again', async () => {
  let { ownZone } = await renderZone();

  await select('No', 'Outer limit');
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, r1Meters: null });
  await expect.element(radio('Keyhole')).toBeChecked();
  await expect.element(page.getByText('Open Keyhole')).toBeVisible();
  expect(fields()).toEqual([['Inner cylinder', '0.5']]);
  await select('Yes', 'Outer limit');
  expect(ownZone()).toEqual(DAEC_KEYHOLE);
});

it('changes all values of a custom zone', async () => {
  let { ownZone } = await renderZone({ zone: zoneFixture({ r1Meters: 30_000 }) });

  await select('Custom');
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 30_000 }));
  // Without an inner part, the inner angle has no effect.
  expect(fields()).toEqual([
    ['Outer radius', '30'],
    ['Outer angle', '360'],
    ['Inner radius', '0'],
  ]);
  await less('Outer angle').click();
  await type('Outer angle', '101');
  await more('Inner radius').click();
  await type('Inner radius', '5');
  await more('Inner angle').click();
  let zone = { r1Meters: 30_000, a1Degrees: 50.5, r2Meters: 5_000, a2Degrees: 15 };
  expect(ownZone()).toEqual(zoneFixture(zone));

  await select('No', 'Outer limit');
  await type('Outer angle', '360');
  await expect.element(page.getByRole('alert')).toHaveTextContent('from 1 to 359');
  expect(ownZone()).toEqual(zoneFixture({ ...zone, r1Meters: null }));
});

it('stays "Custom" while the pilot changes the values, also with those of a keyhole', async () => {
  let { ownZone } = await renderZone({ zone: { ...DAEC_KEYHOLE, a1Degrees: 30 } });

  await expect.element(radio('Custom')).toBeChecked();
  await more('Outer angle').click();
  expect(ownZone()).toEqual(DAEC_KEYHOLE);
  await expect.element(radio('Custom')).toBeChecked();
  await more('Outer angle').click();
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, a1Degrees: 60 });
});

it('accepts the limits between the inner and the outer radius to the meter', async () => {
  let { ownZone } = await renderZone({ zone: { ...DAEC_KEYHOLE, r2Meters: 4_200 } });
  await type('Radius', '4.201');
  expect(ownZone()?.r1Meters).toBe(4_201);
  await type('Radius', '4.1');
  await expect.element(page.getByRole('alert')).toHaveTextContent('from 4.201 to 200');
  await type('Inner cylinder', '4');
  await type('Radius', '4.1');
  await type('Inner cylinder', '4.099');
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, r1Meters: 4_100, r2Meters: 4_099 });
});

it('fixes the direction that the zone has, and counts the bearing around the circle', async () => {
  let { ownZone } = await renderZone({ index: 0, zone: { ...DAEC_KEYHOLE, a1Degrees: 30 } });

  await expect.element(radio('Custom')).toBeChecked();
  await expect.element(radio('Legs')).toBeChecked();
  await expect.element(field('Bearing')).not.toBeInTheDocument();
  // The first leg goes to the east, and the zone is on the other side.
  await select('Fixed', 'Direction');
  await expect.element(field('Bearing')).toHaveValue('267');
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, a1Degrees: 30, style: 'fixed', a12Degrees: 87 });

  await type('Bearing', '350');
  await more('Bearing').click();
  await expect.element(field('Bearing')).toHaveValue('0');
  expect(ownZone()?.a12Degrees).toBe(180);
  await less('Bearing').click();
  await expect.element(field('Bearing')).toHaveValue('350');
  await type('Bearing', '360');
  await expect.element(field('Bearing')).toHaveValue('0');

  await select('Legs', 'Direction');
  expect(ownZone()).toEqual({ ...DAEC_KEYHOLE, a1Degrees: 30 });
});

it('has a sector for an area of an AAT, always with an outer limit', async () => {
  let { ownZone } = await renderZone({ ruleSet: 'aat' });

  expect(types()).toEqual(['cylinder', 'sector', 'custom']);
  await more('Radius').click();
  await select('Sector');
  expect(ownZone()).toEqual({ ...SECTOR, r1Meters: 25_000 });
  expect(fields()).toEqual([
    ['Radius', '25'],
    ['Angle', '90'],
  ]);
  await select('Fixed', 'Direction');
  await expect.element(radio('Sector')).toBeChecked();
  await type('Angle', '360');
  await expect.element(page.getByRole('alert')).toHaveTextContent('from 1 to 359');

  await select('Custom');
  await expect.element(field('Inner radius')).toHaveValue('0');
  await expect.element(page.getByRole('group', { name: 'Outer limit' })).not.toBeInTheDocument();
});

it('has a line only for the start and the finish', async () => {
  let { ownZone } = await renderZone({ index: 3, ruleSet: 'aat' });
  expect(types()).toEqual(['cylinder', 'line', 'keyhole', 'custom']);

  await select('Line');
  expect(ownZone()).toEqual(zoneFixture({ line: true }));
  expect(fields()).toEqual([['Length', '1']]);
  await expect.element(page.getByText('500 m to each side')).toBeVisible();
  await select('Custom');
  expect(ownZone()).toEqual(DAEC_KEYHOLE);
});

it('selects where the distances end at a finish cylinder', async () => {
  let { ownZone } = await renderZone({ index: 3 });
  let choice = page.getByRole('group', { name: 'Distance to' });

  await expect.element(radio('Edge')).toBeChecked();
  await select('Center', 'Distance to');
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 5_000 }));
  await expect.element(radio('Center')).toBeChecked();
  await more('Radius').click();
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 10_000 }));
  await select('Edge', 'Distance to');
  await more('Radius').click();
  expect(ownZone()).toEqual(zoneFixture({ r1Meters: 15_000, distanceToEdge: true }));

  await select('Line');
  await expect.element(choice).not.toBeInTheDocument();
  await select('Cylinder');
  expect(ownZone()).toEqual(RACING_ZONES.finish);

  // The distances of a custom zone also end at the edge while it is a cylinder.
  await select('Custom');
  await expect.element(radio('Edge')).toBeChecked();
  await less('Outer angle').click();
  await expect.element(choice).not.toBeInTheDocument();
});

it.each([0, 1])('has no end of the distances for the point %i before the finish', async (index) => {
  await renderZone({ index, zone: zoneFixture() });
  await expect.element(radio('Cylinder')).toBeChecked();
  await expect.element(page.getByRole('group', { name: 'Distance to' })).not.toBeInTheDocument();
});

it('brings back the zone of the rules', async () => {
  let { ownZone } = await renderZone();
  let reset = page.getByRole('button', { name: 'Use zone of the rules' });

  await expect.element(reset).not.toBeInTheDocument();
  await select('Custom');
  await expect.element(reset).not.toBeInTheDocument();
  await more('Outer radius').click();
  await reset.click();
  expect(ownZone()).toBeUndefined();
  await expect.element(radio('Keyhole')).toBeChecked();
  await expect.element(reset).not.toBeInTheDocument();
});

it('shows a failed change and the buttons for undo and redo', async () => {
  let onSave = vi.fn();
  let { onBack, onClose, ownZone } = await renderZone({}, { onSave, showsHistory: true });

  await page.getByRole('button', { name: 'Retry' }).click();
  expect(onSave).toHaveBeenCalledOnce();
  await select('Cylinder');
  let undo = page.getByRole('button', { name: 'Undo' });
  let { top } = undo.element().getBoundingClientRect();
  await undo.click();
  expect(ownZone()).toBeUndefined();
  // Another type has other rows, and they must not move the button away from the finger.
  expect(undo.element().getBoundingClientRect().top).toBe(top);
  await expect.element(radio('Keyhole')).toBeChecked();

  await page.getByRole('button', { name: 'Back', exact: true }).click();
  expect(onBack).toHaveBeenCalledOnce();
  await page.getByRole('button', { name: 'Back to map' }).click();
  expect(onClose).toHaveBeenCalledOnce();
});

it('is in the language of the settings', async () => {
  applyLocaleSetting('de');
  await renderZone({ zone: zoneFixture({ r1Meters: 1_500 }) });

  await expect.element(page.getByText('Zylinder 1,5 km')).toBeVisible();
  await expect.element(field('Radius')).toHaveValue('1,5');
});
