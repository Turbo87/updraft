<script lang="ts">
  import type { BondedBluetoothDevices } from '#lib/client/bonded-bluetooth-devices.js';
  import type { InternalGpsStatus } from '#lib/client/internal-gps-status.js';

  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import DevicesScreen from './DevicesScreen.svelte';

  const { client, externalDevices } = getAppContext();
  let bondedBluetoothDevices = $state.raw<BondedBluetoothDevices>({ status: 'unsupported' });
  let internalGps = $state.raw<InternalGpsStatus | null>(null);

  onMount(() => {
    let active = true;
    void client
      .getBondedBluetoothDevices()
      .then((result) => {
        if (active) bondedBluetoothDevices = result;
      })
      .catch((error: unknown) => {
        console.error('Failed to query bonded Bluetooth devices', error);
      });

    void updateInternalGps();

    return () => {
      active = false;
    };
  });

  async function updateInternalGps(): Promise<void> {
    try {
      internalGps = await client.getInternalGpsStatus();
    } catch (error) {
      console.error('Failed to query the internal GPS', error);
    }
  }

  // The pilot can change the location access in the Android settings and return to this page.
  function onvisibilitychange(): void {
    if (document.visibilityState === 'visible') void updateInternalGps();
  }
</script>

<svelte:document {onvisibilitychange} />

<DevicesScreen
  devices={externalDevices.current}
  initialized={externalDevices.initialized}
  {bondedBluetoothDevices}
  {internalGps}
  onEnabledChange={(deviceId, enabled) => client.setExternalDeviceEnabled(deviceId, enabled)}
/>
