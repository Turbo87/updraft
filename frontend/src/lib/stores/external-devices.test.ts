import type { Topic } from '#lib/protocol/generated/Topic.js';

import { describe, expect, it } from 'vitest';

import { settingsFixture } from '#lib/settings.fixture.js';
import { ExternalDevicesStore } from './external-devices.svelte';

describe('ExternalDevicesStore', () => {
  it('marks the first external-device topic as initialized', () => {
    let store = new ExternalDevicesStore();

    expect(store.initialized).toBe(false);

    store.apply({
      topic: 'externalDevices',
      value: [
        {
          deviceId: 1,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '127.0.0.1',
          port: 4353,
        },
      ],
    });

    expect(store.initialized).toBe(true);
    expect(store.current).toEqual([
      {
        deviceId: 1,
        enabled: true,
        connectionStatus: 'notConnected',
        type: 'tcp',
        host: '127.0.0.1',
        port: 4353,
      },
    ]);
  });

  it('replaces the complete ordered device list', () => {
    let store = new ExternalDevicesStore();
    store.apply({
      topic: 'externalDevices',
      value: [
        {
          deviceId: 1,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '127.0.0.1',
          port: 4353,
        },
      ],
    });

    store.apply({
      topic: 'externalDevices',
      value: [
        {
          deviceId: 2,
          enabled: false,
          connectionStatus: 'notConnected',
          type: 'bluetooth',
          address: '00:11:22:33:44:55',
        },
        {
          deviceId: 1,
          enabled: true,
          connectionStatus: 'notConnected',
          type: 'tcp',
          host: '192.0.2.1',
          port: 10110,
        },
      ],
    });

    expect(store.current).toEqual([
      {
        deviceId: 2,
        enabled: false,
        connectionStatus: 'notConnected',
        type: 'bluetooth',
        address: '00:11:22:33:44:55',
      },
      {
        deviceId: 1,
        enabled: true,
        connectionStatus: 'notConnected',
        type: 'tcp',
        host: '192.0.2.1',
        port: 10110,
      },
    ]);
  });

  it('ignores unrelated topics before initialization', () => {
    let store = new ExternalDevicesStore();
    let topic: Topic = {
      topic: 'settings',
      value: settingsFixture({ climbAverageMethod: 'normalizedEma' }),
    };

    store.apply(topic);

    expect(store.initialized).toBe(false);
    expect(store.current).toEqual([]);
  });
});
