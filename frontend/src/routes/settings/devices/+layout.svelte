<script lang="ts">
  import type { Snippet } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import DevicesLockedScreen from '#lib/replay/DevicesLockedScreen.svelte';

  type Props = { children: Snippet };

  let { children }: Props = $props();

  const { replay } = getAppContext();
</script>

{#if replay.current}<DevicesLockedScreen />{:else}{@render children()}{/if}
