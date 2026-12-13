<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet } from '#lib/control-sheet-history.js';
  import { getControlSheet } from '../control-sheet';
  import QnhSheet from './QnhSheet.svelte';

  const { client, qnh } = getAppContext();
  const { setCoveredArea } = getControlSheet();
</script>

<QnhSheet
  qnh={qnh.current}
  setQnh={(value) => client.setQnh(value)}
  onCoveredArea={setCoveredArea}
  onClose={closeControlSheet}
/>
