<!--
@component
The action bar of a page in the map inspector, with buttons to navigate to the
target and to pin it.

After Navigate, the sheet closes. If the target cannot be saved, the sheet stays
open and the action bar shows an error.
-->

<script lang="ts">
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { returnToMap } from '#lib/map-inspector-history.js';
  import { m } from '#lib/paraglide/messages.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';

  type Props = {
    target: NavigationTarget;
    /** The label of the navigate button. */
    navigateLabel: string;
  };

  let { target, navigateLabel }: Props = $props();

  const { client } = getAppContext();

  let error = $state(false);
  let busy = $state(false);
  async function navigate() {
    busy = true;
    error = false;
    try {
      if (await client.setNavigationTarget(target)) {
        await returnToMap();
      } else {
        error = true;
      }
    } catch {
      error = true;
    } finally {
      busy = false;
    }
  }
</script>

{#if error}<p class="error" role="alert">{m.navigation_failed()}</p>{/if}
<div class="action-row">
  <Button class="navigate" loading={busy} onclick={navigate}>
    <span aria-hidden="true" class="i-mdi-navigation-variant"></span>
    {navigateLabel}
  </Button>
  <PinTargetButton iconOnly variant="secondary" {target} />
</div>

<style>
  .error {
    margin: 0 0 var(--space-2);
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .action-row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .action-row :global(.navigate) {
    flex: 1;
  }
</style>
