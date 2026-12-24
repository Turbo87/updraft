<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { client, settings } = getAppContext();
</script>

<DeveloperScreen
  settings={settings.current}
  changeSetting={(change) => client.changeSetting(change)}
/>
