<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import Nameplate from '../Nameplate.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The pilot cannot remove the active aircraft. */
    active: boolean;
    onRemove: () => Promise<void>;
  };

  const radioIdsLabel = $props.id();

  let { aircraft, active, onRemove }: Props = $props();

  let confirming = $state(false);
  let pending = $state(false);
  let failed = $state(false);

  function openConfirmation(): void {
    failed = false;
    confirming = true;
  }

  async function remove(): Promise<void> {
    pending = true;
    failed = false;
    try {
      await onRemove();
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/aircraft')}
  backLabel={m.back_to_aircraft_list()}
  title={m.aircraft_title()}
>
  <div class="sections">
    <Nameplate {aircraft} size="large" />
    {#if aircraft.radioIds.length > 0}
      <Card>
        <div class="radio-ids">
          <span id={radioIdsLabel}>{m.radio_ids_label()}</span>
          <ul aria-labelledby={radioIdsLabel}>
            {#each aircraft.radioIds as radioId (radioId)}<li>{radioId}</li>{/each}
          </ul>
        </div>
      </Card>
    {/if}
    {#if active}
      <p>{m.remove_active_aircraft_hint()}</p>
    {:else}
      <Button size="large" variant="destructive-outline" onclick={openConfirmation}>
        {m.remove_aircraft()}
      </Button>
    {/if}
  </div>
</ScreenScaffold>

<ConfirmDialog
  bind:open={confirming}
  title={m.remove_aircraft_confirm_title({ registration: aircraftRegistration(aircraft) })}
  description={m.remove_aircraft_hint()}
  cancelLabel={m.cancel()}
  confirmLabel={m.remove_aircraft()}
  {pending}
  error={failed ? m.remove_aircraft_failed() : undefined}
  onCancel={() => (confirming = false)}
  onConfirm={() => void remove()}
/>

<style>
  .sections {
    display: grid;
    gap: var(--space-6);
  }

  /* The IDs move below the label when they do not fit beside it. No text breaks. */
  .radio-ids {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-4);
    box-sizing: border-box;
    min-height: var(--target-flight);
    padding: var(--space-3) var(--space-5);
    font: var(--text-row-label);
    white-space: nowrap;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0;
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
    list-style: none;
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
