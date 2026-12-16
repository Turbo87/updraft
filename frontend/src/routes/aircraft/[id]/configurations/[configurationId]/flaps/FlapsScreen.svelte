<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { Flaps } from '#lib/protocol/generated/Flaps.js';
  import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import SpeedSymbols from '#lib/SpeedSymbols.svelte';
  import { flapsSummary } from '../../../../configuration-label.js';
  import ValueRow from '../ValueRow.svelte';
  import FlapRow from './FlapRow.svelte';
  import FlapSettingForm from './FlapSettingForm.svelte';
  import ReferenceMassForm from './ReferenceMassForm.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  /** A setting to change or to add, or the reference mass. */
  type Edited =
    'mass' | { index?: number; setting?: FlapSetting; otherSettings: FlapSetting[] } | undefined;

  let { configuration, subtitle, units, backHref, backLabel, onChange }: Props = $props();

  let { flaps, presetFlaps, speeds } = $derived(configuration);
  let settings = $derived(flaps?.settings ?? []);
  let mass = $derived(flaps?.referenceMassKilograms ?? null);
  let massText = $derived.by(() => {
    if (mass === null) return undefined;
    let quantity = massQuantity(units.mass);
    return `${formatDisplayQuantity(mass, quantity)}\u00a0${quantity.unit}`;
  });
  let usesPreset = $derived(JSON.stringify(flaps) === JSON.stringify(presetFlaps));
  let vne = $derived(speeds.vne?.speedMetersPerSecond ?? null);

  let bestSpeeds = $derived(settings.map((setting) => setting.bestFromMetersPerSecond));
  let maxSpeeds = $derived(settings.map((setting) => setting.maxMetersPerSecond));
  let axis = $derived.by(() => {
    let stallSpeed = speeds.stallSpeed?.speedMetersPerSecond ?? null;
    let low = [stallSpeed, ...bestSpeeds].filter((speed) => speed !== null);
    let high = [vne, ...maxSpeeds, ...bestSpeeds].filter((speed) => speed !== null);
    let to = Math.max(...high);
    // A bar without a start needs some space before the lowest maximum speed.
    let from = Math.min(...(low.length > 0 ? low : high.map((speed) => speed / 2)));
    return { from: from - 0.05 * (to - from), to };
  });
  /** The widest name, but not more than the space beside the bars permits. */
  let nameWidth = $derived(Math.min(Math.max(...settings.map(({ name }) => name.length)), 7));

  /**
   * The values in the sheet. The sheet still shows them while it closes, so they do not follow the
   * changes of the list.
   */
  let edited = $state.raw<Edited>();
  let open = $state(false);
  let restoreFailed = $state(false);

  function edit(value: Edited): void {
    edited = value;
    open = true;
  }

  function editSetting(index: number): void {
    edit({
      index,
      setting: settings[index],
      otherSettings: settings.filter((_, other) => other !== index),
    });
  }

  function change(flaps: Flaps | null): Promise<void> {
    return onChange({ type: 'flaps', configurationId: configuration.id, flaps });
  }

  async function store(settings: FlapSetting[], referenceMassKilograms = mass): Promise<void> {
    // Without settings, the mass has no meaning. The preset then has none either.
    if (settings.length === 0) referenceMassKilograms = null;
    await change({ referenceMassKilograms, settings });
    open = false;
  }

  async function restore(): Promise<void> {
    restoreFailed = false;
    try {
      await change(null);
    } catch {
      restoreFailed = true;
    }
  }

  function title(): string {
    if (edited === 'mass') return m.reference_mass_label();
    return edited?.setting
      ? m.flap_setting_title({ name: edited.setting.name })
      : m.add_flap_setting();
  }
</script>

<ScreenScaffold {backHref} {backLabel} title={m.flaps_heading()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p class="hint">{m.preset_unknown_hint()}</p>
    {/if}
    <section>
      {#if settings.length > 0 || !usesPreset}
        <div class="heading">
          <h2>{flapsSummary(flaps)}</h2>
          {#if presetFlaps !== null && !usesPreset}
            <IconButton
              icon="i-mdi-undo-variant"
              label={m.restore_preset_value({ value: flapsSummary(presetFlaps) })}
              onclick={() => void restore()}
            />
          {/if}
        </div>
      {/if}
      {#if restoreFailed}<p class="error" role="alert">{m.aircraft_change_failed()}</p>{/if}
      <Card>
        {#if settings.length > 0}
          <ul class="legend" aria-hidden="true">
            {#if bestSpeeds.some((speed) => speed !== null)}
              <li><span class="key best"></span>{m.flap_best()}</li>
            {/if}
            <li><span class="key permitted"></span>{m.flap_permitted()}</li>
            {#if vne !== null}
              <li><span class="key vne"></span><span><SpeedSymbols text="VNE" /></span></li>
            {/if}
            <li class="unit">{units.speed}</li>
          </ul>
          <div style:--flap-name-width="{nameWidth}ch">
            {#each settings.keys() as index (index)}
              <FlapRow
                {settings}
                {index}
                {axis}
                {vne}
                unit={units.speed}
                onclick={() => editSetting(index)}
              />
            {/each}
          </div>
        {:else}
          <p class="empty">{flaps === null ? m.flaps_unknown_hint() : m.flaps_none_hint()}</p>
        {/if}
      </Card>
    </section>
    {#if settings.length > 0}
      <Card>
        <ValueRow
          label={m.reference_mass_label()}
          detail={m.flap_mass_detail()}
          value={massText ?? m.speed_missing()}
          onclick={() => edit('mass')}
        />
      </Card>
    {/if}
    <Button size="large" variant="secondary" onclick={() => edit({ otherSettings: settings })}>
      <span aria-hidden="true" class="i-mdi-plus"></span>
      {m.add_flap_setting()}
    </Button>
  </div>
</ScreenScaffold>

<SheetDialog {open} title={title()} layout="adaptive" onClose={() => (open = false)}>
  {#if edited === 'mass'}
    <ReferenceMassForm {mass} unit={units.mass} onSave={(mass) => store(settings, mass)} />
  {:else if edited}
    {@const { index, setting, otherSettings } = edited}
    <FlapSettingForm
      {setting}
      unit={units.speed}
      {...massText && { massText }}
      onSave={(newSetting) =>
        store(otherSettings.toSpliced(index ?? otherSettings.length, 0, newSetting))}
      {...setting && { onRemove: () => store(otherSettings) }}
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
    min-height: var(--target-min);
    margin: 0 var(--space-1) var(--space-2);
  }

  h2 {
    margin: 0;
    font: var(--text-row-label);
  }

  p {
    margin: 0;
    font: var(--text-row-detail);
  }

  .hint {
    color: var(--color-text-muted);
  }

  .error {
    margin-block-end: var(--space-2);
    color: var(--color-error-text);
  }

  .empty {
    padding: var(--space-5);
    font: var(--text-body);
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding: var(--space-3) var(--space-5);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    list-style: none;
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .legend .unit {
    margin-inline-start: auto;
  }

  .key {
    width: 1rem;
    height: 0.625rem;
    border-radius: 2px;
  }

  .key.best {
    background: light-dark(var(--color-emerald-600), var(--color-emerald-500));
  }

  .key.permitted {
    background: light-dark(var(--color-slate-300), var(--color-slate-600));
  }

  .key.vne {
    width: 3px;
    height: 1rem;
    border-radius: 0;
    background: var(--color-red-600);
  }
</style>
