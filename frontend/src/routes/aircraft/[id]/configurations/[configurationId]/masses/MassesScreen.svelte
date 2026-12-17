<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity, parseQuantity } from '#lib/quantity.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import PresetTextField from '../../../PresetTextField.svelte';
  import SavedArmField from '../../../SavedArmField.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  let { configuration, subtitle, units, backHref, backLabel, onChange }: Props = $props();

  let configurationId = $derived(configuration.id);
  let { emptyMass, emptyMassFromPreset, presetEmptyMass, maxTakeoffMass, presetMaxTakeoffMass } =
    $derived(configuration);
  let quantity = $derived(massQuantity(units.mass));

  function massText(value: number | null): string | null {
    return value === null ? null : formatDisplayQuantity(value, quantity);
  }

  function parseMass(text: string | null): number | null {
    return text === null ? null : parseQuantity(text, quantity);
  }

  function validate(text: string): string | undefined {
    return text === '' || (parseMass(text) ?? 0) > 0 ? undefined : m.mass_invalid();
  }
</script>

<ScreenScaffold {backHref} {backLabel} title={m.masses_heading()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p>{m.preset_unknown_hint()}</p>
    {/if}
    <Card>
      <div class="fields">
        <!-- The typical mass is only a placeholder, so that the pilot can confirm it with the same number. -->
        <SavedTextField
          label={m.empty_mass_label()}
          unit={quantity.unit}
          placeholder={massText(presetEmptyMass) ?? m.mass_unknown()}
          inputmode="decimal"
          value={emptyMassFromPreset ? '' : (massText(emptyMass) ?? '')}
          hint={(text) =>
            text === '' && presetEmptyMass !== null
              ? m.typical_empty_mass_hint()
              : m.empty_mass_hint()}
          {validate}
          onSave={(text) =>
            onChange({ type: 'emptyMass', configurationId, emptyMass: parseMass(text || null) })}
        />
        <SavedArmField
          label={m.empty_arm_label()}
          value={configuration.emptyArmMeters}
          presetValue={null}
          unit={units.centerOfGravity}
          hint={m.empty_arm_hint()}
          onSave={(armMeters) => onChange({ type: 'emptyArm', configurationId, armMeters })}
        />
        <PresetTextField
          label={m.max_takeoff_mass_label()}
          unit={quantity.unit}
          placeholder={m.mass_unknown()}
          inputmode="decimal"
          value={massText(maxTakeoffMass) ?? ''}
          presetValue={massText(presetMaxTakeoffMass)}
          {validate}
          onSave={(text) =>
            onChange({ type: 'maxTakeoffMass', configurationId, maxTakeoffMass: parseMass(text) })}
        />
        {#if emptyMass !== null && maxTakeoffMass !== null && emptyMass >= maxTakeoffMass}
          <p class="warning">{m.empty_mass_too_high()}</p>
        {/if}
      </div>
    </Card>
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  .fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .warning {
    color: var(--color-caution-text);
    font-weight: 600;
  }
</style>
