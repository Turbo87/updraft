<script lang="ts">
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import FlightsSettings from '#lib/FlightsSettings.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { queryOnReturn } from '#lib/query-on-return.svelte.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';

  const { client, settings } = getAppContext();
  const microphoneAccess = queryOnReturn(() => client.getMicrophoneAccess());

  async function setEngineNoise(enabled: boolean): Promise<void> {
    if (enabled) {
      await client.requestMicrophoneAccess();
      await microphoneAccess.refresh();
    }
    await client.changeSetting({ type: 'microphoneEngineNoise', enabled });
  }
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.flights_heading()}
>
  <FlightsSettings
    engineNoise={settings.current.microphoneEngineNoise}
    {setEngineNoise}
    microphoneAccess={microphoneAccess.current}
  />
</ScreenScaffold>
