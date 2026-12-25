<script lang="ts">
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    target: NavigationTarget;
    iconOnly?: boolean;
    /** Runs after the target is saved. The default opens the Flight View. */
    onNavigate?: () => Promise<void>;
  };
  let { target, iconOnly = false, onNavigate = () => goto(resolve('/')) }: Props = $props();
  const { client } = getAppContext();
  let busy = $state(false);
  let error = $state(false);
  async function navigate() {
    busy = true;
    error = false;
    try {
      if (await client.setNavigationTarget(target)) await onNavigate();
      else error = true;
    } catch {
      error = true;
    } finally {
      busy = false;
    }
  }
</script>

<Button onclick={navigate} loading={busy} aria-label={m.pins_navigate()}>
  {#if iconOnly}<span aria-hidden="true" class="i-mdi-navigation"
    ></span>{:else}{m.pins_navigate()}{/if}
</Button>
{#if error}<p role="alert">{m.navigation_failed()}</p>{/if}
