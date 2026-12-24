<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { client } = getAppContext();
</script>

<DeveloperScreen
  onTurnOff={() => client.changeSetting({ type: 'developerMode', enabled: false })}
/>
