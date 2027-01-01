import type { PublishedExternalDevice } from '#lib/protocol/generated/PublishedExternalDevice';

import { expect } from '@playwright/test';

import { test } from './app';

const device: PublishedExternalDevice = {
  deviceId: 1,
  enabled: true,
  connectionStatus: 'notConnected',
  type: 'tcp',
  host: '127.0.0.1',
  port: 4353,
};

test('adds an external device through the client', async ({ page, app }) => {
  await app.open('/settings/devices');
  await page.getByRole('link', { name: 'Add external device' }).click();
  await page.getByLabel('Host').fill('127.0.0.1');
  await page.getByLabel('Port').fill('4353');
  await page.getByRole('button', { name: 'Add external device' }).click();

  await expect(page).toHaveURL((url) => url.pathname === '/settings/devices');
  expect(await app.externalDeviceCommands()).toEqual([
    ['addExternalDevice', { type: 'tcp', host: '127.0.0.1', port: 4353 }],
  ]);
  await app.emit({ topic: 'externalDevices', value: [device] });
  await expect(page.getByText('127.0.0.1:4353')).toBeVisible();

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('enables, edits, and deletes an external device through the client', async ({ page, app }) => {
  await app.open('/settings/devices');
  await app.emit({ topic: 'externalDevices', value: [device] });
  let enabled = page.getByRole('switch', { name: 'Enabled' });
  await enabled.click();
  await expect
    .poll(() => app.externalDeviceCommands())
    .toEqual([['setExternalDeviceEnabled', 1, false]]);
  await expect(enabled).toBeChecked();
  await app.emit({ topic: 'externalDevices', value: [{ ...device, enabled: false }] });
  await expect(enabled).not.toBeChecked();

  await page.getByRole('link', { name: 'Edit 127.0.0.1:4353' }).click();
  await page.getByLabel('Port').fill('10110');
  await page.getByRole('button', { name: 'Save changes' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/settings/devices');

  await page.getByRole('link', { name: 'Edit 127.0.0.1:4353' }).click();
  await page.getByRole('button', { name: 'Delete external device' }).click();
  await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/settings/devices');

  expect(await app.externalDeviceCommands()).toEqual([
    ['setExternalDeviceEnabled', 1, false],
    ['editExternalDevice', 1, { type: 'tcp', host: '127.0.0.1', port: 10110 }],
    ['deleteExternalDevice', 1],
  ]);

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('shows the values of the other device after a navigation between two devices', async ({
  page,
  app,
}) => {
  await app.open('/settings/devices');
  let otherDevice = { ...device, deviceId: 2, port: 4354 };
  await app.emit({ topic: 'externalDevices', value: [device, otherDevice] });
  await page.getByRole('link', { name: 'Edit 127.0.0.1:4353' }).click();
  await expect(page.getByLabel('Port')).toHaveValue('4353');
  // No link in the app goes directly from one device to another.
  await page.evaluate(() => {
    let link = document.createElement('a');
    link.href = '/settings/devices/2';
    document.body.append(link);
    link.click();
    link.remove();
  });
  await expect(page.getByLabel('Port')).toHaveValue('4354');
  await page.getByLabel('Port').fill('10110');

  await page.goBack();

  await expect(page).toHaveURL(/\/settings\/devices\/1$/);
  await expect(page.getByLabel('Port')).toHaveValue('4353');
});

test('updates the internal GPS notice when the pilot returns to the app', async ({ page, app }) => {
  await app.open('/settings');
  await app.setInternalGpsStatus({ status: 'permissionDenied' });
  await page.getByRole('link', { name: 'External devices' }).click();
  await expect(page.getByText('No internal GPS')).toBeVisible();

  await app.setInternalGpsStatus({ status: 'running' });
  await page.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));

  await expect(page.getByText('No internal GPS')).toBeHidden();
});

test('updates the Bluetooth hint when Bluetooth changes', async ({ page, app }) => {
  let bluetooth: PublishedExternalDevice = {
    deviceId: 1,
    enabled: true,
    connectionStatus: 'receivingData',
    type: 'bluetooth',
    address: '00:11:22:33:44:55',
  };
  await app.open('/settings/devices');
  await app.emit({ topic: 'externalDevices', value: [bluetooth] });
  await expect(page.getByText('Receiving data')).toBeVisible();

  await app.setBondedBluetoothDevices({ status: 'disabled' });
  await app.emit({
    topic: 'externalDevices',
    value: [{ ...bluetooth, connectionStatus: 'notConnected' }],
  });
  await expect(page.getByText('Bluetooth is turned off')).toBeVisible();

  await app.setBondedBluetoothDevices({ status: 'available', devices: [] });
  await page.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));
  await expect(page.getByText('Bluetooth is turned off')).toBeHidden();
});
