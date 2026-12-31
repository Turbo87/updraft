<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import GlideSettings from '#lib/GlideSettings.svelte';

  const { client, settings } = getAppContext();
</script>

<GlideSettings
  arrivalReserve={settings.current.arrivalReserve}
  altitudeUnit={settings.current.units.altitude}
  setArrivalReserve={(reserve) => client.changeSetting({ type: 'arrivalReserve', reserve })}
  timeReserve={settings.current.timeReserve}
  setTimeReserve={(reserve) => client.changeSetting({ type: 'timeReserve', reserve })}
/>
