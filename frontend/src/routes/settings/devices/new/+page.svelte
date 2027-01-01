<script lang="ts">
  import type { ConnectionSpec } from '#lib/protocol/generated/ConnectionSpec.js';

  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { goUp } from '#lib/go-up.js';
  import ExternalDeviceForm from '../ExternalDeviceForm.svelte';

  const { client } = getAppContext();

  async function addExternalDevice(spec: ConnectionSpec): Promise<void> {
    await client.addExternalDevice(spec);
    goUp(resolve('/settings/devices'));
  }
</script>

<ExternalDeviceForm
  getBondedBluetoothDevices={() => client.getBondedBluetoothDevices()}
  onSave={addExternalDevice}
/>
