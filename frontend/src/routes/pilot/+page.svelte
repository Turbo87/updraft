<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import PilotScreen from './PilotScreen.svelte';

  const { client, pilots, settings } = getAppContext();
</script>

{#if pilots.active}
  {let pilot = $derived(pilots.active)}
  <PilotScreen
    {pilot}
    units={settings.current.units}
    onChange={(change) => client.changePilot(pilot.id, change)}
  />
{/if}
