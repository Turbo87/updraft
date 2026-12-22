<script lang="ts">
  import type { BondedBluetoothDevices } from '#lib/client/bonded-bluetooth-devices.js';

  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import { queryInternalGps } from '#lib/internal-gps.svelte.js';
  import DevicesScreen from './DevicesScreen.svelte';

  const { client, externalDevices } = getAppContext();
  let bondedBluetoothDevices = $state.raw<BondedBluetoothDevices>({ status: 'unsupported' });
  const internalGps = queryInternalGps(client);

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

    return () => {
      active = false;
    };
  });
</script>

<DevicesScreen
  devices={externalDevices.current}
  initialized={externalDevices.initialized}
  {bondedBluetoothDevices}
  internalGps={internalGps.current}
  onEnabledChange={(deviceId, enabled) => client.setExternalDeviceEnabled(deviceId, enabled)}
/>
