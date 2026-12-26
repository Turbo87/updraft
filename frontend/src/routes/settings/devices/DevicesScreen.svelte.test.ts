import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import DevicesScreen from './DevicesScreen.svelte';

function deviceScreenProps() {
  return {
    devices: [],
    initialized: true,
    bondedBluetoothDevices: { status: 'unsupported' },
    internalGps: null,
    onEnabledChange: async () => {},
  } satisfies ComponentProps<typeof DevicesScreen>;
}

describe('DevicesScreen.svelte', () => {
  it.each([
    [413, false],
    [413, true],
    [544, true],
    [915, false],
    [915, true],
  ] as const)(
    'lays out responsive device cards at width %s when initialized is %s',
    async (width, initialized) => {
      await withViewport(async (root) => {
        await page.viewport(width, 600);
        root.style.setProperty('--safe-area-left', '24px');
        root.style.setProperty('--safe-area-right', '12px');
        render(DevicesScreen, {
          ...deviceScreenProps(),
          devices: [
            {
              deviceId: 1,
              enabled: true,
              connectionStatus: 'notConnected',
              type: 'tcp',
              host: '192.0.2.1',
              port: 4353,
            },
            {
              deviceId: 2,
              enabled: false,
              connectionStatus: 'notConnected',
              type: 'tcp',
              host: '192.0.2.2',
              port: 4353,
            },
          ],
          initialized,
        });
        let cards = initialized
          ? page
              .getByRole('listitem')
              .all()
              .map((item) => item.element().firstElementChild!)
          : [...document.querySelectorAll('.skeleton-card')].map((item) => item.firstElementChild!);
        expect(cards).toHaveLength(2);
        let cardWidth = width <= 544 ? width : 416;
        for (let card of cards) {
          let bounds = card.getBoundingClientRect();
          expect([bounds.left, bounds.width]).toEqual([
            width <= 544 ? 0 : (width - cardWidth) / 2 + 6,
            cardWidth,
          ]);
          if (initialized) {
            let link = card.querySelector('a')!;
            expect(getComputedStyle(link).borderTopWidth).toBe('1px');
            expect([
              getComputedStyle(link).paddingLeft,
              getComputedStyle(link).paddingRight,
            ]).toEqual(width <= 544 ? ['44px', '28px'] : ['20px', '16px']);
            expect(link.getBoundingClientRect().height).toBe(56);
            link.focus();
            expect(getComputedStyle(link).outlineOffset).toBe('-3px');
          } else {
            expect(bounds.height).toBe(80);
            expect(getComputedStyle(card.parentElement!).animationName).toContain(
              'devices-loading-pulse',
            );
          }
        }
        expect(cards[1].getBoundingClientRect().top - cards[0].getBoundingClientRect().bottom).toBe(
          12,
        );
      });
    },
  );

  it('waits for the first external-device topic before showing the list state', async () => {
    render(DevicesScreen, {
      ...deviceScreenProps(),
      initialized: false,
    });

    await expect.element(page.getByText('Loading external devices…')).toBeInTheDocument();
    await expect.element(page.getByText('No external devices configured.')).not.toBeInTheDocument();
  });

  it('shows an empty state without creating a default device', async () => {
    render(DevicesScreen, deviceScreenProps());

    await expect
      .element(page.getByRole('heading', { name: 'External devices', exact: true }))
      .toBeInTheDocument();
    await expect.element(page.getByText('No external devices configured.')).toBeInTheDocument();
    await expect
      .element(
        page.getByText('Add a TCP or Bluetooth connection to receive GPS, altitude, and traffic.'),
      )
      .toBeInTheDocument();
  });

  it('links back to the Settings screen', async () => {
    render(DevicesScreen, deviceScreenProps());

    await expect
      .element(page.getByRole('link', { name: 'Back to settings' }))
      .toHaveAttribute('href', '/settings');
  });

  it('links to device creation and configured-device editing', async () => {
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 4,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 4353,
        },
        {
          deviceId: 5,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'bluetooth',
          address: '00:11:22:33:44:55',
        },
      ],
    });

    await expect
      .element(page.getByRole('link', { name: 'Add external device' }))
      .toHaveAttribute('href', '/settings/devices/new');
    await expect
      .element(page.getByRole('link', { name: 'Edit 192.0.2.1:4353' }))
      .toHaveAttribute('href', '/settings/devices/4');
    await expect
      .element(page.getByRole('link', { name: 'Edit 00:11:22:33:44:55' }))
      .toHaveAttribute('href', '/settings/devices/5');
  });

  it('summarizes TCP and Bluetooth devices without showing the standard SPP UUID', async () => {
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 1,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 4353,
        },
        {
          deviceId: 2,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'bluetooth',
          address: '00:11:22:33:44:55',
        },
        {
          deviceId: 3,
          enabled: false,
          connectionStatus: 'notConnected',
          type: 'bluetooth',
          address: 'AA:BB:CC:DD:EE:FF',
          serviceUuid: '12345678-1234-1234-1234-123456789abc',
        },
      ],
      bondedBluetoothDevices: {
        status: 'available',
        devices: [{ address: '00:11:22:33:44:55', name: 'Flight recorder' }],
      },
    });

    await expect.element(page.getByText('TCP', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('192.0.2.1:4353', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('Flight recorder', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('00:11:22:33:44:55', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('AA:BB:CC:DD:EE:FF', { exact: true })).toBeInTheDocument();
    await expect
      .element(page.getByText('12345678-1234-1234-1234-123456789abc', { exact: true }))
      .toBeInTheDocument();
    await expect
      .element(page.getByText('00001101-0000-1000-8000-00805F9B34FB', { exact: true }))
      .not.toBeInTheDocument();
  });

  it('shows the name of a bonded Bluetooth device that arrives after the device list', async () => {
    let props = {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 2,
          enabled: true,
          connectionStatus: 'notConnected' as const,
          type: 'bluetooth' as const,
          address: '00:11:22:33:44:55',
        },
      ],
    };
    let view = await render(DevicesScreen, props);

    let row = page.getByRole('listitem');
    await expect.element(row.getByText('00:11:22:33:44:55', { exact: true })).toBeInTheDocument();

    await view.rerender({
      ...props,
      bondedBluetoothDevices: {
        status: 'available',
        devices: [{ address: '00:11:22:33:44:55', name: 'Flight recorder' }],
      },
    });

    await expect.element(row.getByText('Flight recorder', { exact: true })).toBeInTheDocument();
  });

  it('shows the published enabled state for each device', async () => {
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 4,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 4353,
        },
        {
          deviceId: 7,
          enabled: false,
          connectionStatus: 'notConnected',
          type: 'bluetooth',
          address: '00:11:22:33:44:55',
        },
      ],
    });

    let rows = page.getByRole('listitem');
    await expect.element(rows.nth(0).getByRole('switch', { name: 'Enabled' })).toBeChecked();
    await expect.element(rows.nth(1).getByRole('switch', { name: 'Enabled' })).not.toBeChecked();
    await expect
      .element(rows.nth(0).getByText('Not connected', { exact: true }))
      .toBeInTheDocument();
    await expect.element(rows.nth(1).getByText('Disabled', { exact: true })).toBeInTheDocument();
  });

  it.each([
    ['notConnected', 'Not connected', 'Check that the device is on and in range.'],
    ['noData', 'No data', 'the device sends nothing'],
    ['unreadableData', 'Unreadable data', 'Check its baud rate'],
  ] as const)(
    'shows the problem and what to check for %s',
    async (connectionStatus, label, hint) => {
      render(DevicesScreen, {
        ...deviceScreenProps(),
        devices: [
          { deviceId: 4, enabled: true, connectionStatus, type: 'tcp', host: '192.0.2.1', port: 1 },
        ],
      });

      let row = page.getByRole('listitem');
      await expect.element(row.getByText(label, { exact: true })).toBeVisible();
      await expect.element(row.getByText(hint)).toBeVisible();
    },
  );

  it.each([
    ['disabled', 'Bluetooth is turned off'],
    ['permissionDenied', 'Allow Nearby Devices access'],
  ] as const)(
    'explains that Bluetooth is %s only for Bluetooth devices without a connection',
    async (status, reason) => {
      let bluetooth = { enabled: true, type: 'bluetooth' as const, address: '00:11:22:33:44:55' };
      render(DevicesScreen, {
        ...deviceScreenProps(),
        bondedBluetoothDevices: { status },
        devices: [
          { ...bluetooth, deviceId: 1, connectionStatus: 'notConnected' },
          { ...bluetooth, deviceId: 2, connectionStatus: 'noData' },
          {
            deviceId: 3,
            enabled: true,
            connectionStatus: 'notConnected',
            type: 'tcp',
            host: '192.0.2.1',
            port: 1,
          },
        ],
      });

      let rows = page.getByRole('listitem');
      await expect.element(rows.nth(0).getByText('Not connected', { exact: true })).toBeVisible();
      await expect.element(rows.nth(0).getByText(reason)).toBeVisible();
      await expect.element(rows.nth(0).getByText('in range')).not.toBeInTheDocument();
      await expect.element(rows.nth(1).getByText('the device sends nothing')).toBeVisible();
      await expect.element(rows.nth(2).getByText('in range')).toBeVisible();
    },
  );

  it('removes the hint when the device sends data', async () => {
    let device = { deviceId: 4, enabled: true, type: 'tcp' as const, host: '192.0.2.1', port: 1 };
    let view = await render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [{ ...device, connectionStatus: 'noData' }],
    });
    let row = page.getByRole('listitem');
    await expect.element(row.getByText('the device sends nothing')).toBeVisible();

    await view.rerender({ devices: [{ ...device, connectionStatus: 'receivingData' }] });

    await expect.element(row.getByText('Receiving data', { exact: true })).toBeVisible();
    await expect.element(row.getByText('the device sends nothing')).not.toBeInTheDocument();
  });

  it('shows no connection hint for a disabled device', async () => {
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 4,
          enabled: false,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 1,
        },
      ],
    });

    let row = page.getByRole('listitem');
    await expect.element(row.getByText('Disabled', { exact: true })).toBeVisible();
    await expect.element(row.getByText('Not connected')).not.toBeInTheDocument();
    await expect.element(row.getByText('Check that the device')).not.toBeInTheDocument();
  });

  it('requests an enabled change and waits for a published device update', async () => {
    let onEnabledChange = vi.fn(async () => {});
    let device = {
      deviceId: 4,
      enabled: true,
      connectionStatus: 'notConnected' as const,
      type: 'tcp' as const,
      host: '192.0.2.1',
      port: 4353,
    };
    let view = await render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [device],
      onEnabledChange,
    });

    let enabledSwitch = page.getByRole('switch', { name: 'Enabled' });
    await enabledSwitch.click();

    expect(onEnabledChange).toHaveBeenCalledExactlyOnceWith(4, false);
    await expect.element(enabledSwitch).toBeChecked();

    await view.rerender({
      devices: [{ ...device, enabled: false }],
      initialized: true,
      bondedBluetoothDevices: { status: 'unsupported' },
      onEnabledChange,
    });
    await expect.element(enabledSwitch).not.toBeChecked();

    await enabledSwitch.click();
    expect(onEnabledChange).toHaveBeenNthCalledWith(2, 4, true);
  });

  it('disables only the switch whose command is pending', async () => {
    let pendingChange = Promise.withResolvers<void>();
    let onEnabledChange = vi.fn(() => pendingChange.promise);
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 4,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 4353,
        },
        {
          deviceId: 7,
          enabled: false,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.2',
          port: 4353,
        },
      ],
      onEnabledChange,
    });

    let switches = page.getByRole('switch', { name: 'Enabled' });
    await switches.nth(0).click();

    await expect.element(switches.nth(0)).toBeDisabled();
    await expect.element(switches.nth(1)).toBeEnabled();

    pendingChange.resolve();
    await expect.element(switches.nth(0)).toBeEnabled();
  });

  it('restores the published state and shows an error when a command fails', async () => {
    let onEnabledChange = vi.fn(async () => {
      throw new Error('driver stopped');
    });
    render(DevicesScreen, {
      ...deviceScreenProps(),
      devices: [
        {
          deviceId: 4,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 4353,
        },
      ],
      onEnabledChange,
    });

    let enabledSwitch = page.getByRole('switch', { name: 'Enabled' });
    await enabledSwitch.click();

    await expect.element(enabledSwitch).toBeChecked();
    await expect.element(enabledSwitch).toBeEnabled();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not update this device.');
  });

  it.each([
    [{ status: 'permissionDenied' }, 'Location access is not allowed'],
    [{ status: 'locationOff' }, 'Location is turned off'],
    [{ status: 'unavailable', reason: 'no gps provider' }, 'This device has no usable GPS'],
  ] as const)('explains why the internal GPS does not run: %o', async (internalGps, reason) => {
    render(DevicesScreen, { ...deviceScreenProps(), internalGps });

    let notice = page.getByRole('status');
    await expect.element(notice).toHaveTextContent('No internal GPS');
    await expect.element(notice).toHaveTextContent(reason);
  });

  it.each([null, { status: 'running' }] as const)(
    'shows no internal GPS notice for %o',
    async (internalGps) => {
      render(DevicesScreen, { ...deviceScreenProps(), internalGps });

      await expect.element(page.getByText('No external devices configured.')).toBeVisible();
      await expect.element(page.getByRole('status')).not.toBeInTheDocument();
    },
  );
});
