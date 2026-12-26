<script lang="ts">
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import VarioSettings from '#lib/VarioSettings.svelte';

  const { client, settings } = getAppContext();
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.vario_settings_heading()}
>
  <VarioSettings
    audioVario={settings.current.audioVario}
    setAudioVario={(enabled) => client.changeSetting({ type: 'audioVario', enabled })}
    method={settings.current.climbAverageMethod}
    energyCompensation={settings.current.energyCompensation}
    setEnergyCompensation={(enabled) =>
      client.changeSetting({ type: 'energyCompensation', enabled })}
    setMethod={(method) => client.changeSetting({ type: 'climbAverageMethod', method })}
  />
</ScreenScaffold>
