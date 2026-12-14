<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import Nameplate from '../Nameplate.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The pilot cannot remove the active aircraft. */
    active: boolean;
    onRemove: () => Promise<void>;
  };

  let { aircraft, active, onRemove }: Props = $props();

  let identity = $derived(
    [aircraft.competitionId, ...aircraft.radioIds].filter(Boolean).join(', '),
  );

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
    <Card>
      <ListRow
        href={resolve('/aircraft/[id]/identity', { id: aircraft.id })}
        icon="i-mdi-card-account-details-outline"
        label={m.identity_heading()}
        detail={identity || m.identity_empty()}
        size="large"
      />
    </Card>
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

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
