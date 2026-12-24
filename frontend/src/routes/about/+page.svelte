<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import AboutScreen from './AboutScreen.svelte';
  import { collectMapSourceAttributions } from './map-attribution';

  const { client, mapState, settings } = getAppContext();
  const attributions = collectMapSourceAttributions(mapState.map);
</script>

<AboutScreen
  {attributions}
  commitSha={__BUILD_COMMIT_SHA__}
  locale={getLocale()}
  timestamp={__BUILD_TIMESTAMP__}
  developerMode={settings.current.developerMode}
  onUnlock={() => client.changeSetting({ type: 'developerMode', enabled: true })}
/>
