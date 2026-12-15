<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import GlidePerformanceControls from '#lib/GlidePerformanceControls.svelte';

  const { client, glidePerformance } = getAppContext();
</script>

<GlidePerformanceControls
  ballast={glidePerformance.current.ballast}
  setBallast={(value) => client.setBallast(value)}
/>
