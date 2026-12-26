<script lang="ts">
  import type { BondedBluetoothDevices } from '#lib/client/bonded-bluetooth-devices.js';

  import { getAppContext } from '#lib/app-context.js';
  import { queryInternalGps } from '#lib/internal-gps.svelte.js';
  import DevicesScreen from './DevicesScreen.svelte';

  const { client, externalDevices } = getAppContext();
  let bondedBluetoothDevices = $state.raw<BondedBluetoothDevices>({ status: 'unsupported' });
  const internalGps = queryInternalGps(client);

  async function updateBondedBluetoothDevices(): Promise<void> {
    try {
      bondedBluetoothDevices = await client.getBondedBluetoothDevices();
    } catch (error) {
      console.error('Failed to query bonded Bluetooth devices', error);
    }
  }

  // A changed connection status can mean that the pilot turned Bluetooth on or off.
  $effect(() => {
    void externalDevices.current;
    void updateBondedBluetoothDevices();
  });

  function onvisibilitychange(): void {
    if (document.visibilityState === 'visible') void updateBondedBluetoothDevices();
  }
</script>

<svelte:document {onvisibilitychange} />

<DevicesScreen
  devices={externalDevices.current}
  initialized={externalDevices.initialized}
  {bondedBluetoothDevices}
  internalGps={internalGps.current}
  onEnabledChange={(deviceId, enabled) => client.setExternalDeviceEnabled(deviceId, enabled)}
/>
