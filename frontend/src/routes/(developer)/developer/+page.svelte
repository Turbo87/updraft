<script lang="ts">
  import type { OgnStatus } from '#lib/client/index.js';

  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { client, settings } = getAppContext();

  let canDisable = $state(false);
  let ognStatus = $state.raw<OgnStatus | null>(null);

  onMount(async () => {
    try {
      canDisable = !(await client.isDeveloperModeAlwaysOn());
    } catch (error) {
      console.error('Failed to query whether developer mode is always on', error);
    }
  });

  onMount(() => {
    let subscription = client.subscribeOgnStatus(
      (status) => (ognStatus = status),
      (error) => console.warn('Could not subscribe to the status of the OGN requests', error),
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close the subscription to the OGN requests', error);
      });
    };
  });
</script>

<DeveloperScreen
  settings={settings.current}
  {ognStatus}
  {canDisable}
  changeSetting={(change) => client.changeSetting(change)}
/>
