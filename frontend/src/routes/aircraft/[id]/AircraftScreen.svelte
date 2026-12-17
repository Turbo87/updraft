<script lang="ts">
  import type { AircraftConfigurationSource } from '#lib/protocol/generated/AircraftConfigurationSource.js';
  import type { AircraftPresetConfiguration } from '#lib/protocol/generated/AircraftPresetConfiguration.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import { configurationName, configurationSummary } from '../configuration-label.js';
  import { engineSummary } from '../engine-label.js';
  import { equipmentSummary } from '../equipment-label.js';
  import Nameplate from '../Nameplate.svelte';
  import { seatsLabel } from '../seats-label.js';
  import AddConfigurationForm from './AddConfigurationForm.svelte';
  import ConfigurationRows from './ConfigurationRows.svelte';
  import RemoveButton from './RemoveButton.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The pilot cannot remove the active aircraft. */
    active: boolean;
    units: UnitSettings;
    /** The configurations of the preset that the aircraft does not have. */
    presetConfigurations: AircraftPresetConfiguration[];
    onAddConfiguration: (name: string, source: AircraftConfigurationSource) => Promise<void>;
    onRemove: () => Promise<void>;
  };

  let { aircraft, active, units, presetConfigurations, onAddConfiguration, onRemove }: Props =
    $props();

  const configurationsHeading = $props.id();

  /** With one configuration, its rows show here, without a name. */
  let [configuration, ...otherConfigurations] = $derived(aircraft.configurations);

  let adding = $state(false);

  let identity = $derived(
    [aircraft.competitionId, ...aircraft.radioIds].filter(Boolean).join(', '),
  );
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
      <div class="separator"></div>
      <ListRow
        href={resolve('/aircraft/[id]/seats', { id: aircraft.id })}
        icon="i-mdi-seat"
        label={m.seats_and_baggage_heading()}
        detail={seatsLabel(aircraft.seats)}
        size="large"
      />
      <div class="separator"></div>
      <ListRow
        href={resolve('/aircraft/[id]/engine', { id: aircraft.id })}
        icon="i-mdi-engine"
        label={m.engine_heading()}
        detail={engineSummary(aircraft, units)}
        size="large"
      />
      <div class="separator"></div>
      <ListRow
        href={resolve('/aircraft/[id]/equipment', { id: aircraft.id })}
        icon="i-mdi-toolbox-outline"
        label={m.equipment_and_ballast_heading()}
        detail={equipmentSummary(aircraft, units)}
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
    <Button size="large" variant="secondary" onclick={() => (adding = true)}>
      <span aria-hidden="true" class="i-mdi-plus"></span>
      {m.add_configuration()}
    </Button>
    {#if active}
      <p>{m.remove_active_aircraft_hint()}</p>
    {:else}
      <RemoveButton
        label={m.remove_aircraft()}
        question={m.remove_aircraft_confirm_title({ registration: aircraftRegistration(aircraft) })}
        description={m.remove_aircraft_hint()}
        error={m.remove_aircraft_failed()}
        {onRemove}
      />
    {/if}
  </div>
</ScreenScaffold>

<SheetDialog
  open={adding}
  title={m.add_configuration()}
  layout="adaptive"
  onClose={() => (adding = false)}
>
  <AddConfigurationForm {aircraft} {presetConfigurations} {units} onAdd={onAddConfiguration} />
</SheetDialog>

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
