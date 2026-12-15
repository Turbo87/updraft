<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration, aircraftType } from '#lib/aircraft-label.js';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import {
    configurationName,
    configurationNameProblem,
    defaultConfigurationName,
  } from '../../../configuration-label.js';
  import ConfigurationRows from '../../ConfigurationRows.svelte';
  import PresetTextField from '../../PresetTextField.svelte';
  import RemoveButton from '../../RemoveButton.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    configuration: PublishedAircraftConfiguration;
    /** The pilot cannot remove the active configuration, and not the last one of an aircraft. */
    active: boolean;
    units: UnitSettings;
    onChange: (change: AircraftChange) => Promise<void>;
    onRemove: () => Promise<void>;
  };

  let { aircraft, configuration, active, units, onChange, onRemove }: Props = $props();

  let others = $derived(aircraft.configurations.filter(({ id }) => id !== configuration.id));
</script>

<ScreenScaffold
  backHref={resolve('/aircraft/[id]', { id: aircraft.id })}
  backLabel={m.back_to_aircraft()}
  title={configurationName(configuration)}
  subtitle={`${aircraftRegistration(aircraft)}, ${aircraftType(aircraft)}`}
>
  <div class="sections">
    <Card>
      <ConfigurationRows aircraftId={aircraft.id} {configuration} {units} />
    </Card>
    <Card>
      <div class="name">
        <PresetTextField
          label={m.configuration_name_label()}
          placeholder={defaultConfigurationName(configuration)}
          value={configuration.name ?? ''}
          presetValue={configuration.presetName}
          validate={(text) =>
            configurationNameProblem(text || (configuration.presetName ?? ''), others)}
          onSave={(name) =>
            onChange({ type: 'configurationName', configurationId: configuration.id, name })}
        />
      </div>
    </Card>
    {#if active}
      <p>{m.remove_active_configuration_hint()}</p>
    {:else if others.length > 0}
      <RemoveButton
        label={m.remove_configuration()}
        question={m.remove_configuration_confirm_title({ name: configurationName(configuration) })}
        description={m.remove_configuration_hint()}
        error={m.remove_configuration_failed()}
        {onRemove}
      />
    {/if}
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    gap: var(--space-6);
  }

  .name {
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
