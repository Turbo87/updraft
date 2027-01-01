import { expect } from '@playwright/test';

import { aircraftFixture, fleetFixture } from '../../frontend/src/lib/aircraft.fixture';
import { loadFixture, takeoffMassFixture } from '../../frontend/src/lib/load.fixture';
import { pilotsFixture } from '../../frontend/src/lib/pilots.fixture';
import { test } from './app';

test('asks for the empty mass and returns to the flight setup', async ({ page, app }) => {
  let [{ id, configurations }] = aircraftFixture().aircraft;
  await app.open('/menu');
  await page.getByRole('link', { name: 'Flight setup' }).click();
  await page.getByRole('button', { name: 'Enter empty mass' }).click();

  await page.getByRole('textbox', { name: 'Empty mass' }).fill('262,5');
  // The button in the title bar also saves the mass.
  await page.getByRole('link', { name: 'Back to the flight setup' }).click();
  await expect(page).toHaveURL(/\/flight-setup$/);
  expect(await app.settingsCommands()).toEqual([
    [
      'changeAircraft',
      id,
      { type: 'emptyMass', configurationId: configurations[0]!.id, emptyMass: 262.5 },
    ],
  ]);

  await app.emit({ topic: 'load', value: loadFixture({ takeoffMass: takeoffMassFixture() }) });
  await expect(page.getByRole('button', { name: 'Takeoff mass' })).toContainText('348 of 525 kg');
});

test('replaces the typical empty mass from the details', async ({ page, app }) => {
  await app.open('/flight-setup');
  let takeoffMass = { ...takeoffMassFixture(), emptyMassFromPreset: true };
  await app.emit({ topic: 'load', value: loadFixture({ takeoffMass }) });
  await page.getByRole('button', { name: 'Takeoff mass' }).click();
  await page.getByRole('button', { name: 'Enter your empty mass' }).click();

  await expect(page.getByRole('dialog')).toBeHidden();
  await expect(page.getByRole('textbox', { name: 'Empty mass' })).toHaveAttribute(
    'placeholder',
    '270',
  );
  // The system Back button returns to the flight setup, without the details.
  await page.goBack();
  await expect(page).toHaveURL(/\/flight-setup\?/);
  await expect(page.getByRole('dialog')).toBeHidden();
});

test('enters a missing arm from the details', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8] = fleet.aircraft;
  await app.open('/flight-setup');
  await app.emit({ topic: 'aircraft', value: fleet });
  let takeoffMass = {
    ...takeoffMassFixture(),
    centerOfGravity: { type: 'missing' as const, arms: [{ type: 'pilot' as const }], limits: true },
  };
  await app.emit({ topic: 'load', value: loadFixture({ takeoffMass }) });
  await page.getByRole('button', { name: 'Takeoff mass' }).click();
  await page.getByRole('button', { name: 'Pilot No arm' }).click();
  await page.getByRole('textbox', { name: 'Arm of the seat' }).fill('-540');
  // The button in the title bar also saves the arm.
  await page.getByRole('link', { name: 'Back to the flight setup' }).click();

  await page.getByRole('button', { name: 'Takeoff mass' }).click();
  await page.getByRole('button', { name: 'Limits of the center of gravity Not set' }).click();
  await page.getByRole('button', { name: 'For all masses' }).click();
  await page.getByRole('textbox', { name: /^Aft limit/ }).fill('390');
  await page.getByRole('button', { name: 'Save' }).click();
  await expect(page.getByRole('dialog')).toBeHidden();
  let range = { forwardMeters: 0.28, cautionMeters: null, aftMeters: 0.39 };
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8!.id, { type: 'seatArm', seat: 'front', armMeters: -0.54 }],
    [
      'changeAircraft',
      ls8!.id,
      {
        type: 'centerOfGravityLimits',
        configurationId: ls8!.configurations[0]!.id,
        limits: { type: 'allMasses', range },
      },
    ],
  ]);
});

test('changes the crew and the water', async ({ page, app }) => {
  let pilot = pilotsFixture().activePilotId;
  let fleet = fleetFixture();
  let ask21 = fleet.aircraft[1]!;
  await app.open('/flight-setup');
  await app.emit({
    topic: 'aircraft',
    value: {
      ...fleet,
      activeAircraftId: ask21.id,
      activeConfigurationId: ask21.configurations[0]!.id,
    },
  });
  await page.getByRole('link', { name: 'Crew and baggage' }).click();

  await page.getByText('Rear', { exact: true }).click();
  await app.emit({
    topic: 'load',
    value: loadFixture({ secondPerson: { mass: 85, inFront: true } }),
  });
  await page.getByRole('button', { name: 'Increase Second person by 1 kg' }).click();
  // The system Back button also saves the mass.
  await page.getByRole('textbox', { name: 'Your mass' }).fill('92');
  await page.goBack();

  await page.getByRole('link', { name: 'Water' }).click();
  await page.getByRole('button', { name: 'Increase Tail by 0.5 L' }).click();
  expect(await app.settingsCommands()).toEqual([
    ['changeLoad', ask21.id, { type: 'pilotSeat', rear: true }],
    ['changeLoad', ask21.id, { type: 'secondPersonMass', mass: 86 }],
    ['changePilot', pilot, { type: 'mass', mass: 92 }],
    ['setTankWater', 'Tail', 0.5],
  ]);
});

test('adds equipment to the aircraft and takes it on board', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8] = fleet.aircraft;
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: 'Equipment and ballast' }).click();
  await page.getByRole('button', { name: 'Add equipment' }).click();
  await page.getByRole('textbox', { name: 'Name' }).fill('Oxygen');
  await page.getByRole('textbox', { name: 'Mass' }).fill('4,4');
  await page.getByRole('button', { name: 'Save' }).click();
  await expect(page.getByRole('dialog')).toBeHidden();

  await app.open('/flight-setup');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Equipment and ballast' }).click();
  await page.getByText('Fin battery').click();
  await page.getByRole('button', { name: 'Increase Nose by 2.5 kg' }).click();

  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8!.id, { type: 'equipmentOnBoard', name: 'Fin battery', onBoard: true }],
    ['changeAircraft', ls8!.id, { type: 'trimBallastPieces', name: 'Nose', pieces: 1 }],
  ]);
});

test('enters the fuel capacity and then the fuel', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8, ...others] = fleet.aircraft;
  let fuel = { capacityLiters: null, consumptionLitersPerHour: 69, armMeters: null };
  let jet = { ...ls8!, engine: { type: 'sustainer' as const, drive: 'jet' as const }, fuel };
  await app.open('/flight-setup');
  await app.emit({ topic: 'aircraft', value: { ...fleet, aircraft: [jet, ...others] } });
  await page.getByRole('link', { name: 'Fuel Capacity not set' }).click();
  await page.getByRole('button', { name: 'Enter fuel capacity' }).click();
  await page.getByRole('textbox', { name: 'Fuel capacity' }).fill('22');
  // The system Back button also saves the capacity.
  await page.goBack();

  await expect(page).toHaveURL(/\/flight-setup\/fuel/);
  let known = { ...jet, fuel: { ...fuel, capacityLiters: 22 } };
  await app.emit({ topic: 'aircraft', value: { ...fleet, aircraft: [known, ...others] } });
  await page.getByRole('button', { name: 'Increase Fuel by 1 L' }).click();
  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8!.id, { type: 'fuelCapacity', capacityLiters: 22 }],
    ['changeAircraft', ls8!.id, { type: 'fuelOnBoard', liters: 1 }],
  ]);
});

test('returns from the aircraft list to the page that opened it', async ({ page, app }) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Flight setup' }).click();
  // The Main Menu also has a link with the registration, and it shows until the navigation ends.
  await expect(page.getByRole('heading', { name: 'Flight setup' })).toBeVisible();
  await page.getByRole('link', { name: 'D-1234' }).click();
  await page.getByRole('link', { name: 'Edit D-1234' }).click();
  await page.getByRole('link', { name: 'Back to the aircraft list' }).click();
  await page.getByRole('link', { name: 'Back to the flight setup' }).click();

  await page.getByRole('link', { name: 'Back to main menu' }).click();
  await expect(page.getByRole('heading', { name: 'Main menu' })).toBeVisible();
  await page.getByRole('link', { name: 'D-1234' }).click();
  await expect(page.getByRole('link', { name: 'Back to main menu' })).toBeVisible();
});

test('returns to the flight setup after a selection in the aircraft list', async ({
  page,
  app,
}) => {
  let fleet = fleetFixture();
  let [ls8] = fleet.aircraft;
  await app.open('/menu');
  await app.emit({ topic: 'aircraft', value: fleet });
  await page.getByRole('link', { name: 'Flight setup' }).click();
  // The Main Menu also has a link with the registration, and it shows until the navigation ends.
  await expect(page.getByRole('heading', { name: 'Flight setup' })).toBeVisible();
  await page.getByRole('link', { name: 'D-0008' }).click();
  await page.getByRole('button', { name: 'Fly D-0008, 18 m' }).click();

  await expect(page).toHaveURL(/\/flight-setup$/);
  expect(await app.settingsCommands()).toEqual([
    ['selectAircraft', ls8!.id, ls8!.configurations[1]!.id],
  ]);

  // The browser history no longer contains the aircraft list.
  await page.goBack();
  await expect(page).toHaveURL(/\/flight-setup$/);
});
