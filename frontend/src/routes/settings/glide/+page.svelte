<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import GlideSettings from '#lib/GlideSettings.svelte';

  const { aircraft, client, settings } = getAppContext();
</script>

<GlideSettings
  aircraft={aircraft.current}
  arrivalReserve={settings.current.arrivalReserve}
  altitudeUnit={settings.current.units.altitude}
  setArrivalReserve={(reserve) => client.changeSetting({ type: 'arrivalReserve', reserve })}
  getPresets={() => client.getAircraftPresets()}
  setPreset={(presetId, configurationId) => client.setAircraftPreset(presetId, configurationId)}
/>
