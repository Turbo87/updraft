<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import AboutScreen from './AboutScreen.svelte';
  import { collectMapSourceAttributions } from './map-attribution';

  const { mapState } = getAppContext();
  const attributions = collectMapSourceAttributions(mapState.map);
</script>

<AboutScreen
  {attributions}
  commitSha={__BUILD_COMMIT_SHA__}
  locale={getLocale()}
  timestamp={__BUILD_TIMESTAMP__}
/>
