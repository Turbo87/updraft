<script lang="ts">
  import type { Pilot } from '#lib/protocol/generated/Pilot.js';
  import type { PilotChange } from '#lib/protocol/generated/PilotChange.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity, parseQuantity } from '#lib/quantity.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { MAX_NAME_LENGTH } from '#lib/text-limits.js';

  type Props = {
    pilot: Pilot;
    units: UnitSettings;
    onChange: (change: PilotChange) => Promise<void>;
  };

  let { pilot, units, onChange }: Props = $props();

  let quantity = $derived(massQuantity(units.mass));

  function parseMass(text: string): number {
    return parseQuantity(text, quantity) ?? 0;
  }

  function validateMass(text: string): string | undefined {
    return parseMass(text) > 0 ? undefined : m.mass_invalid();
  }
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.pilot_heading()}
>
  <Card>
    <div class="fields">
      <SavedTextField
        label={m.pilot_name_label()}
        maxlength={MAX_NAME_LENGTH}
        autocapitalize="words"
        spellcheck="false"
        value={pilot.name ?? ''}
        onSave={(name) => onChange({ type: 'name', name: name || null })}
      />
      <SavedTextField
        label={m.pilot_mass_label()}
        unit={quantity.unit}
        inputmode="decimal"
        value={formatDisplayQuantity(pilot.mass, quantity)}
        validate={validateMass}
        onSave={(text) => onChange({ type: 'mass', mass: parseMass(text) })}
      />
      <SavedTextField
        label={m.second_person_usual_mass_label()}
        unit={quantity.unit}
        inputmode="decimal"
        value={formatDisplayQuantity(pilot.secondPersonMass, quantity)}
        validate={validateMass}
        hint={() => m.second_person_usual_mass_hint()}
        onSave={(text) => onChange({ type: 'secondPersonMass', secondPersonMass: parseMass(text) })}
      />
    </div>
  </Card>
</ScreenScaffold>

<style>
  .fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
    padding: var(--space-4) var(--space-5) var(--space-5);
  }
</style>
