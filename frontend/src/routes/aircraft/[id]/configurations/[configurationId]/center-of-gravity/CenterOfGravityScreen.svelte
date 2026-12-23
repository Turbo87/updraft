<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Limits } from './limits.js';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import { cautionText, rangeText } from '#lib/center-of-gravity/center-of-gravity.js';
  import CenterOfGravityChart from '#lib/center-of-gravity/CenterOfGravityChart.svelte';
  import CenterOfGravityResult from '#lib/center-of-gravity/CenterOfGravityResult.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import { limitsSummary } from '../../../../configuration-label.js';
  import ValueRow from '../ValueRow.svelte';
  import { limitsFrom, limitsList } from './limits.js';
  import LimitsForm from './LimitsForm.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** The result for the active configuration, or `null` for all others. */
    centerOfGravity: CenterOfGravity | null;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  let { configuration, centerOfGravity, subtitle, units, backHref, backLabel, onChange }: Props =
    $props();

  const id = $props.id();

  let { centerOfGravityLimits: limits, presetCenterOfGravityLimits: presetLimits } =
    $derived(configuration);
  let list = $derived(limitsList(limits));
  let usesPreset = $derived(JSON.stringify(limits) === JSON.stringify(presetLimits));
  let masses = $derived<[number | null, number | null]>([
    configuration.emptyMass,
    configuration.maxTakeoffMass,
  ]);
  let mass = $derived(massQuantity(units.mass));

  /**
   * The limits in the sheet, or no limits for new ones. The sheet still shows them while it closes, so
   * this value does not follow the changes of the list.
   */
  let edited = $state.raw<{ limits?: Limits; otherLimits: Limits[] }>();
  let open = $state(false);
  let restoreFailed = $state(false);

  function edit(index: number): void {
    edited = { limits: list[index], otherLimits: list.filter((_, other) => other !== index) };
    open = true;
  }

  function change(limits: Limits[]): Promise<void> {
    return onChange({
      type: 'centerOfGravityLimits',
      configurationId: configuration.id,
      limits: limitsFrom(limits),
    });
  }

  async function store(limits: Limits[]): Promise<void> {
    await change(limits);
    open = false;
  }

  async function restore(): Promise<void> {
    restoreFailed = false;
    try {
      await change([]);
    } catch {
      restoreFailed = true;
    }
  }

  function massLabel(kilograms: number | null): string {
    if (kilograms === null) return m.center_of_gravity_all_masses();
    let text = `${formatDisplayQuantity(kilograms, mass)}\u00a0${mass.unit}`;
    return m.center_of_gravity_at_mass({ mass: text });
  }

  function title(): string {
    return edited?.limits ? massLabel(edited.limits.mass) : addLabel(edited?.otherLimits.length);
  }

  function addLabel(count = 0): string {
    return count === 0 ? m.center_of_gravity_add_limits() : m.center_of_gravity_add_mass();
  }
</script>

<ScreenScaffold {backHref} {backLabel} title={m.center_of_gravity_label()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p>{m.preset_unknown_hint()}</p>
    {/if}
    <section aria-labelledby="{id}-limits">
      <div class="heading">
        <h2 id="{id}-limits">{m.center_of_gravity_limits_heading()}</h2>
        {#if presetLimits !== null && !usesPreset}
          <IconButton
            icon="i-mdi-undo-variant"
            label={m.restore_preset_value({ value: limitsSummary(presetLimits, units) })}
            onclick={() => void restore()}
          />
        {/if}
      </div>
      {#if restoreFailed}<p class="error" role="alert">{m.change_failed()}</p>{/if}
      <Card>
        {#each list as { mass, range }, index (mass)}
          <ValueRow
            label={massLabel(mass)}
            detail={cautionText(range, units.centerOfGravity)}
            value={rangeText(range, units.centerOfGravity)}
            onclick={() => edit(index)}
          />
        {:else}
          <p class="empty">{m.center_of_gravity_limits_unknown_hint()}</p>
        {/each}
      </Card>
    </section>
    <Button size="large" variant="secondary" onclick={() => edit(list.length)}>
      <span aria-hidden="true" class="i-mdi-plus"></span>
      {addLabel(list.length)}
    </Button>
    {#if centerOfGravity}
      <section aria-labelledby="{id}-result">
        <div class="heading">
          <h2 id="{id}-result">{m.center_of_gravity_current_load()}</h2>
        </div>
        <Card>
          <div class="result"><CenterOfGravityResult {centerOfGravity} {masses} {units} /></div>
        </Card>
      </section>
    {/if}
    {#if limits && centerOfGravity?.type !== 'known'}
      <Card><div class="result"><CenterOfGravityChart {limits} {masses} {units} /></div></Card>
    {/if}
  </div>
</ScreenScaffold>

<SheetDialog {open} title={title()} layout="adaptive" onClose={() => (open = false)}>
  {#if edited}
    {let { limits, otherLimits } = $derived(edited)}
    {let restoresPreset = $derived(otherLimits.length === 0 && presetLimits !== null)}
    <LimitsForm
      {limits}
      {otherLimits}
      {units}
      onSave={store}
      {...limits && !restoresPreset && { onRemove: () => store(otherLimits) }}
    />
  {/if}
</SheetDialog>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  .heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    margin: 0 var(--space-1) var(--space-2);
  }

  .heading:has(:global(button)) {
    min-height: var(--target-min);
  }

  h2 {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .error {
    margin-block-end: var(--space-2);
    color: var(--color-error-text);
  }

  .empty {
    padding: var(--space-5);
    color: var(--color-text);
    font: var(--text-body);
  }

  .result {
    padding: var(--space-4) var(--space-5);
  }
</style>
