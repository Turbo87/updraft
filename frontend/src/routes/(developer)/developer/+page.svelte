<script lang="ts">
  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { client, settings } = getAppContext();

  let canDisable = $state(false);

  onMount(async () => {
    try {
      canDisable = !(await client.isDeveloperModeAlwaysOn());
    } catch (error) {
      console.error('Failed to query whether developer mode is always on', error);
    }
  });
</script>

<DeveloperScreen
  settings={settings.current}
  {canDisable}
  changeSetting={(change) => client.changeSetting(change)}
/>
