<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, HANDICAP_QUANTITY, parseQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import PresetTextField from '../../../PresetTextField.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  let { configuration, subtitle, backHref, backLabel, onChange }: Props = $props();

  let configurationId = $derived(configuration.id);

  function handicapText(value: number | null): string | null {
    return value === null ? null : formatDisplayQuantity(value, HANDICAP_QUANTITY);
  }

  function parseHandicap(text: string | null): number | null {
    return text === null ? null : parseQuantity(text, HANDICAP_QUANTITY);
  }

  function validate(text: string): string | undefined {
    return text === '' || (parseHandicap(text) ?? 0) > 0 ? undefined : m.handicap_invalid();
  }
</script>

<ScreenScaffold {backHref} {backLabel} title={m.handicaps_heading()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p>{m.preset_unknown_hint()}</p>
    {/if}
    <Card>
      <div class="fields">
        <PresetTextField
          label={m.dmst_index_label()}
          placeholder={m.handicap_unknown()}
          inputmode="decimal"
          value={handicapText(configuration.dmstIndex) ?? ''}
          presetValue={handicapText(configuration.presetDmstIndex)}
          hint={() => m.dmst_index_hint()}
          {validate}
          onSave={(text) =>
            onChange({ type: 'dmstIndex', configurationId, dmstIndex: parseHandicap(text) })}
        />
        <PresetTextField
          label={m.olc_handicap_label()}
          placeholder={m.handicap_unknown()}
          inputmode="decimal"
          value={handicapText(configuration.olcHandicap) ?? ''}
          presetValue={handicapText(configuration.presetOlcHandicap)}
          {validate}
          onSave={(text) =>
            onChange({ type: 'olcHandicap', configurationId, olcHandicap: parseHandicap(text) })}
        />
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
</style>
