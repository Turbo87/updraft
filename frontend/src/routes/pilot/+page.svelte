<script lang="ts">
  import { beforeNavigate } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import PilotScreen from './PilotScreen.svelte';

  const { client, pilots, settings } = getAppContext();

  // The system Back button does not take the focus from a field. Without this, the text is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });
</script>

{#if pilots.active}
  {@const pilot = pilots.active}
  <PilotScreen
    {pilot}
    units={settings.current.units}
    onChange={(change) => client.changePilot(pilot.id, change)}
  />
{/if}
