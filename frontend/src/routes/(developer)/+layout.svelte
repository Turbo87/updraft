<!--
@component
Opens the Main Menu instead of the developer pages while developer mode is off. The system Back can
still reach them after the mode went off.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';

  type Props = { children: Snippet };

  let { children }: Props = $props();

  const app = getAppContext();

  $effect(() => {
    // A link between two developer pages can replace the navigation to the Main Menu.
    void page.route.id;
    // The saved settings are not known before the first topics.
    if (app.modeNumber === 0 || app.settings.current.developerMode) return;
    void goto(resolve('/menu'), { replace: true });
  });
</script>

{@render children()}
