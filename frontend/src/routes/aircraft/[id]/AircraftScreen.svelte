<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { configurationName, configurationSummary } from '../configuration-label.js';
  import Nameplate from '../Nameplate.svelte';
  import ConfigurationRows from './ConfigurationRows.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The pilot cannot remove the active aircraft. */
    active: boolean;
    units: UnitSettings;
    onRemove: () => Promise<void>;
  };

  let { aircraft, active, units, onRemove }: Props = $props();

  const configurationsHeading = $props.id();

  /** With one configuration, its rows show here, without a name. */
  let [configuration, ...otherConfigurations] = $derived(aircraft.configurations);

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
      {#if configuration && otherConfigurations.length === 0}
        <div class="separator"></div>
        <ConfigurationRows aircraftId={aircraft.id} {configuration} {units} />
      {/if}
    </Card>
    {#if otherConfigurations.length > 0}
      <section aria-labelledby={configurationsHeading}>
        <h2 id={configurationsHeading}>{m.aircraft_configurations_heading()}</h2>
        <Card>
          {#each aircraft.configurations as configuration, index (configuration.id)}
            {#if index > 0}<div class="separator"></div>{/if}
            <ListRow
              href={resolve('/aircraft/[id]/configurations/[configurationId]', {
                id: aircraft.id,
                configurationId: configuration.id,
              })}
              label={configurationName(configuration)}
              detail={configurationSummary(configuration, units)}
              size="large"
            />
          {/each}
        </Card>
      </section>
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

  .separator {
    border-block-start: 1px solid var(--color-separator);
  }

  h2 {
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
