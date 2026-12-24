<!--
@component
Opens the Main Menu instead of the developer pages while developer mode is off. The system Back can
still reach them after the mode went off.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';

  type Props = { children: Snippet };

  let { children }: Props = $props();

  const app = getAppContext();

  // The saved settings are not known before the first topics.
  $effect(() => {
    if (app.modeNumber === 0 || app.settings.current.developerMode) return;
    void goto(resolve('/menu'), { replace: true });
  });
</script>

{@render children()}
