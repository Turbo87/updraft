import { expect } from '@playwright/test';

import {
  ka8SuggestionsFixture,
  ls8SuggestionsFixture,
} from '../../frontend/src/lib/aircraft-presets.fixture';
import { fleetFixture, JS3_FLAPS } from '../../frontend/src/lib/aircraft.fixture';
import { test } from './app';

test('selects and removes an aircraft', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8, ask21] = fleet.aircraft;
  await app.open('/');
  await app.emit({ topic: 'aircraft', value: fleet });

  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'D-0008' }).click();
  await page.getByRole('button', { name: 'Fly this one: D-0021' }).click();
  let configurationId = ask21!.configurations[0]!.id;
  expect(await app.settingsCommands()).toEqual([['selectAircraft', ask21!.id, configurationId]]);
  await app.emit({
    topic: 'aircraft',
    value: {
      ...fleet,
      activeAircraftId: ask21!.id,
      activeConfigurationId: configurationId,
    },
  });
  await expect(page.getByRole('group', { name: 'D-0021' })).toHaveAttribute('aria-current', 'true');

  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('button', { name: 'Remove aircraft' }).click();
  await page
    .getByRole('alertdialog', { name: 'Remove D-0008?' })
    .getByRole('button', { name: 'Remove aircraft' })
    .click();
  await expect(page).toHaveURL(/\/aircraft$/);
  expect((await app.settingsCommands()).at(-1)).toEqual(['removeAircraft', ls8!.id]);

  // The browser history no longer contains the page of the removed aircraft.
  await page.goBack();
  await expect(page).toHaveURL(/\/aircraft$/);
  await page.goBack();
  await expect(page).toHaveURL(/\/menu/);
});

test('adds an aircraft from a preset', async ({ page, app }) => {
  await app.open('/menu');
  await page.evaluate(
    (suggestions) => window.__updraftFake!.setAircraftSuggestions(suggestions),
    ls8SuggestionsFixture(),
  );
  await page.getByRole('link', { name: 'D-1234' }).click();
  await page.getByRole('button', { name: 'Add aircraft' }).click();
  await page.getByRole('textbox', { name: 'Registration' }).fill('d-0008');
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'LS 8 15 m, 15 m neo winglets, 18 m' }).click();
  await page.getByRole('checkbox', { name: '18 m' }).click();

  // Back keeps the answers.
  await page.goBack();
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Registration' })).toHaveValue('d-0008');
  await page.getByRole('button', { name: 'Next' }).click();
  await page.getByRole('button', { name: 'LS 8 15 m, 15 m neo winglets, 18 m' }).click();
  await expect(page.getByRole('checkbox', { name: '18 m' })).toBeChecked();

  await page.getByRole('button', { name: 'Next' }).click();
  await page.getByRole('button', { name: 'Aircraft database: 4X' }).click();
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await page.getByRole('checkbox', { name: /DD0008/ }).click();
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await page.getByRole('button', { name: 'Yes' }).click();

  await expect(page).toHaveURL(/\/aircraft\/00000000-0000-4000-8000-000000000099$/);
  expect(await app.settingsCommands()).toEqual([
    [
      'addAircraft',
      {
        registration: 'D-0008',
        competitionId: '4X',
        radioIds: ['DD0008'],
        typeName: null,
        presetId: 'ls-8',
        presetConfigurationIds: ['18m'],
        flyConfiguration: 0,
      },
    ],
  ]);

  // Back skips all pages of the flow.
  await page.goBack();
  await expect(page).toHaveURL(/\/aircraft$/);
  await page.goBack();
  await expect(page).toHaveURL(/\/menu/);
});

test('adds an aircraft without a preset', async ({ page, app }) => {
  await app.open('/aircraft');
  await page.evaluate(
    (suggestions) => window.__updraftFake!.setAircraftSuggestions(suggestions),
    ka8SuggestionsFixture(),
  );
  await page.getByRole('button', { name: 'Add aircraft' }).click();
  await page.getByRole('textbox', { name: 'Registration' }).fill('D-0022');
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Continue without a preset' }).click();
  await expect(page.getByRole('textbox', { name: 'Type' })).toHaveValue('Ka-8');
  await page.getByRole('button', { name: 'Next' }).click();
  await page.getByRole('button', { name: 'It does not have one' }).click();
  await page.getByRole('button', { name: 'None of these' }).click();
  await page.getByRole('button', { name: 'Yes' }).click();

  await expect(page).toHaveURL(/\/aircraft\/00000000-0000-4000-8000-000000000099$/);
  expect(await app.settingsCommands()).toEqual([
    [
      'addAircraft',
      {
        registration: 'D-0022',
        competitionId: null,
        radioIds: [],
        typeName: 'Ka-8',
        presetId: null,
        presetConfigurationIds: [],
        flyConfiguration: 0,
      },
    ],
  ]);
});

test('changes the identity of an aircraft', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  await app.open('/aircraft');
  await page.evaluate(
    (suggestions) => window.__updraftFake!.setAircraftSuggestions(suggestions),
    ls8SuggestionsFixture(),
  );
  await app.emit({
    topic: 'aircraft',
    value: { ...fleet, aircraft: [{ ...ls8, radioIds: [] }, ...fleet.aircraft.slice(1)] },
  });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: 'Identity L8' }).click();

  await page.getByRole('button', { name: 'Add DD0008' }).click();
  await page.getByRole('textbox', { name: 'Competition ID' }).fill('aB');

  // The system Back button also saves the text.
  await page.goBack();
  await expect(page.getByRole('link', { name: 'Identity L8' })).toBeVisible();
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8.id, { type: 'addRadioId', radioId: 'DD0008' }],
    ['changeAircraft', ls8.id, { type: 'competitionId', competitionId: 'aB' }],
  ]);
});

test('changes the polar of a configuration', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  let configuration = ls8.configurations[1]!;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Polar and wing area' }).click();

  // Enter goes to the next field.
  await page.getByRole('textbox', { name: 'Sink of point 3' }).fill('1.9');
  await page.keyboard.press('Enter');
  await page.keyboard.type('380');
  await expect(page.getByRole('textbox', { name: 'Reference mass' })).toHaveValue('380');

  // The system Back button asks before it discards the changes.
  await page.goBack();
  let question = page.getByRole('alertdialog', { name: 'Discard the changes?' });
  await expect(question).toBeVisible();
  await page.goBack();
  await expect(question).toBeHidden();
  await expect(page.getByRole('textbox', { name: 'Reference mass' })).toHaveValue('380');

  await page.getByRole('button', { name: 'Save' }).click();
  let polar = {
    points: configuration.polar!.values.points.with(2, {
      ...configuration.polar!.values.points[2],
      sinkMetersPerSecond: 1.9,
    }),
    referenceMassKilograms: 380,
  };
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8.id, { type: 'polar', configurationId: configuration.id, polar }],
  ]);
});

test('changes the water tanks of a configuration', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  let configuration = ls8.configurations[1]!;
  let [wing, tail] = configuration.waterTanks!;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Water ballast 2 tanks, 195.5 L' }).click();

  // The system Back button closes only the sheet.
  await page.getByRole('button', { name: 'Tail' }).click();
  let sheet = page.getByRole('dialog', { name: 'Tail' });
  await expect(sheet).toBeVisible();
  await page.goBack();
  await expect(sheet).toBeHidden();
  await expect(page.getByRole('heading', { name: 'Water ballast' })).toBeVisible();

  // Enter goes to the next field and saves on the last one.
  await page.getByRole('button', { name: 'Tail' }).click();
  await sheet.getByRole('textbox', { name: 'Capacity' }).fill('7.5');
  await page.keyboard.press('Enter');
  await page.keyboard.type('430');
  await page.keyboard.press('Enter');
  await page.keyboard.type('4200');
  await page.keyboard.press('Enter');
  await expect(sheet).toBeHidden();

  let waterTanks = [
    wing,
    { ...tail, capacityLiters: 7.5, dump: { timeSeconds: 270 }, armMeters: 4.2 },
  ];
  expect(await app.settingsCommands()).toEqual([
    [
      'changeAircraft',
      ls8.id,
      { type: 'waterTanks', configurationId: configuration.id, waterTanks },
    ],
  ]);
});

test('changes the VNE of a configuration', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  let configuration = ls8.configurations[1]!;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Speeds VNE 280 km/h, VS 69 km/h' }).click();
  await expect(page.getByRole('term').first()).toHaveText('3000 m');

  await page.getByRole('button', { name: 'VNE' }).click();
  let sheet = page.getByRole('dialog', { name: 'VNE' });
  await sheet.getByRole('textbox', { name: 'Up to' }).fill('3000');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Enter');
  await expect(sheet).toBeHidden();

  let vne = { ...configuration.speeds.vne, constantUpToMeters: 3000 };
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8.id, { type: 'vne', configurationId: configuration.id, vne }],
  ]);
});

test('changes a flap setting of a configuration', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  let configuration = ls8.configurations[1]!;
  configuration.flaps = JS3_FLAPS;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Flaps 6 settings' }).click();

  await page.getByRole('button', { name: '3 Best 110–120 max. 230' }).click();
  let sheet = page.getByRole('dialog', { name: 'Flap setting 3' });
  await sheet.getByRole('textbox', { name: 'Maximum speed' }).fill('225');
  await page.keyboard.press('Enter');
  await expect(sheet).toBeHidden();

  let settings = JS3_FLAPS.settings.map((setting) =>
    setting.name === '3' ? { ...setting, maxMetersPerSecond: 225 / 3.6 } : setting,
  );
  let flaps = { ...JS3_FLAPS, settings };
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8.id, { type: 'flaps', configurationId: configuration.id, flaps }],
  ]);
});

test('changes a handicap of a configuration with the Back button', async ({ page, app }) => {
  let fleet = fleetFixture();
  let ls8 = fleet.aircraft[0]!;
  let configuration = ls8.configurations[1]!;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Handicaps DMSt 114, OLC 114' }).click();

  await page.getByRole('textbox', { name: 'OLC handicap' }).fill('113');
  await page.goBack();
  await expect(page.getByRole('link', { name: 'Handicaps' })).toBeVisible();
  expect(await app.settingsCommands()).toEqual([
    [
      'changeAircraft',
      ls8.id,
      { type: 'olcHandicap', configurationId: configuration.id, olcHandicap: 113 },
    ],
  ]);
});

test('adds, renames, and removes a configuration', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8, ask21] = fleet.aircraft;
  let added = {
    ...ls8!.configurations[0]!,
    id: '00000000-0000-4000-8000-000000000098',
    presetConfigurationId: '15m-neo',
    name: '15 m neo winglets',
    presetName: '15 m neo winglets',
  };
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();

  // The system Back button closes only the dialog.
  await page.getByRole('button', { name: 'Add configuration' }).click();
  let dialog = page.getByRole('dialog', { name: 'Add configuration' });
  await expect(dialog).toBeVisible();
  await page.goBack();
  await expect(dialog).toBeHidden();
  await expect(page).toHaveURL(new RegExp(`/aircraft/${ls8!.id}$`));

  // The preset also has 15 m and 18 m, but the aircraft has them already.
  await page.getByRole('button', { name: 'Add configuration' }).click();
  await expect(dialog.getByRole('radio')).toHaveCount(3);
  await dialog.getByRole('radio', { name: '15 m neo winglets' }).click();
  await dialog.getByRole('button', { name: 'Add' }).click();
  await app.emit({
    topic: 'aircraft',
    value: {
      ...fleet,
      aircraft: [{ ...ls8!, configurations: [...ls8!.configurations, added] }, ask21!],
    },
  });
  await expect(page.getByRole('heading', { name: '15 m neo winglets' })).toBeVisible();

  // The system Back button also saves the name.
  await page.getByRole('textbox', { name: 'Name' }).fill('Competition');
  await page.goBack();
  await page.getByRole('link', { name: '15 m neo winglets' }).click();
  await page.getByRole('button', { name: 'Remove configuration' }).click();
  await page
    .getByRole('alertdialog', { name: 'Remove 15 m neo winglets?' })
    .getByRole('button', { name: 'Remove configuration' })
    .click();
  await expect(page).toHaveURL(new RegExp(`/aircraft/${ls8!.id}$`));

  expect(await app.settingsCommands()).toEqual([
    [
      'addAircraftConfiguration',
      ls8!.id,
      '15 m neo winglets',
      { type: 'preset', presetConfigurationId: '15m-neo' },
    ],
    [
      'changeAircraft',
      ls8!.id,
      { type: 'configurationName', configurationId: added.id, name: 'Competition' },
    ],
    ['removeAircraftConfiguration', ls8!.id, added.id],
  ]);
});

test('starts again when the answers are gone', async ({ page, app }) => {
  await app.open('/aircraft/add/fly');

  await expect(page.getByRole('heading', { name: 'What is the registration?' })).toBeVisible();
  await expect(page).toHaveURL(/\/aircraft\/add$/);
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page).toHaveURL(/\/aircraft$/);
});

test('restores the scroll position only after Back', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await app.open('/');
  await app.emit({ topic: 'aircraft', value: fleetFixture() });
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'D-0008' }).click();
  await page.getByRole('link', { name: 'Edit D-0021' }).click();
  let handicaps = page.getByRole('link', { name: 'Handicaps' });
  let scrollTop = () => page.getByRole('main').evaluate((main) => main.scrollTop);
  await expect(handicaps).toBeVisible();
  // At the end of the page, a click on the link does not scroll.
  await page.getByRole('main').evaluate((main) => (main.scrollTop = main.scrollHeight));
  let end = await scrollTop();
  expect(end).toBeGreaterThan(0);

  await handicaps.click();
  await expect(page).toHaveURL(/handicaps$/);
  expect(await scrollTop()).toBe(0);
  await page.getByRole('link', { name: 'Back to the aircraft', exact: true }).click();
  await expect(handicaps).toBeVisible();
  expect(await scrollTop()).toBe(end);

  await handicaps.click();
  await expect(page).toHaveURL(/handicaps$/);
  await page.goBack();
  await expect(handicaps).toBeVisible();
  expect(await scrollTop()).toBe(end);

  await page.getByRole('link', { name: 'Back to the aircraft list' }).click();
  await page.getByRole('link', { name: 'Edit D-0021' }).click();
  await expect(handicaps).toBeVisible();
  expect(await scrollTop()).toBe(0);
});
