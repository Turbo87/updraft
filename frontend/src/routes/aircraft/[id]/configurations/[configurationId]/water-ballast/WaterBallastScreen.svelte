<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaterTank } from '#lib/protocol/generated/WaterTank.js';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatQuantity, volumeQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import { waterTanksSummary } from '../../../../configuration-label.js';
  import { formatDumpTime } from './dump-time.js';
  import WaterTankForm from './WaterTankForm.svelte';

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

  let { waterTanks, presetWaterTanks } = $derived(configuration);
  let tanks = $derived(waterTanks ?? []);
  let usesPreset = $derived(JSON.stringify(waterTanks) === JSON.stringify(presetWaterTanks));
  let quantity = $derived(volumeQuantity(units.volume));

  /**
   * The tank in the sheet, or no tank for a new one. The sheet still shows it while it closes, so this
   * value does not follow the changes of the list.
   */
  let edited = $state.raw<{ index: number; tank?: WaterTank; otherTanks: WaterTank[] }>();
  let open = $state(false);
  let restoreFailed = $state(false);

  function edit(index: number): void {
    edited = {
      index,
      tank: tanks[index],
      otherTanks: tanks.filter((_, other) => other !== index),
    };
    open = true;
  }

  function change(waterTanks: WaterTank[] | null): Promise<void> {
    return onChange({ type: 'waterTanks', configurationId: configuration.id, waterTanks });
  }

  /** Replaces or adds the tank at an index. Without a tank, it removes the tank at the index. */
  async function store(index: number, tank?: WaterTank): Promise<void> {
    let end = tanks.slice(index + 1);
    await change([...tanks.slice(0, index), ...(tank ? [tank] : []), ...end]);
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

  function dumpText({ dump }: WaterTank): string {
    if (dump === null) return m.water_tank_no_dump();
    if (dump.timeSeconds === null) return m.water_tank_dump_time_unknown();
    return m.water_tank_dump_time({ time: formatDumpTime(dump.timeSeconds) });
  }
</script>

<ScreenScaffold {backHref} {backLabel} title={m.water_ballast_heading()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p class="hint">{m.preset_unknown_hint()}</p>
    {/if}
    <section>
      {#if tanks.length > 0 || !usesPreset}
        <div class="heading">
          <h2>{waterTanksSummary(waterTanks, units)}</h2>
          {#if presetWaterTanks !== null && !usesPreset}
            <IconButton
              icon="i-mdi-undo-variant"
              label={m.restore_preset_value({ value: waterTanksSummary(presetWaterTanks, units) })}
              onclick={() => void restore()}
            />
          {/if}
        </div>
      {/if}
      {#if restoreFailed}<p class="error" role="alert">{m.aircraft_change_failed()}</p>{/if}
      <Card>
        {#each tanks as tank, index (tank.name)}
          <button type="button" class="tank" aria-haspopup="dialog" onclick={() => edit(index)}>
            <span class="values">
              <span class="text">
                <span class="name">{tank.name}</span>
                <span class="detail">{dumpText(tank)}</span>
              </span>
              <span class="capacity">
                {formatQuantity(tank.capacityLiters, quantity)}&nbsp;{quantity.unit}
              </span>
            </span>
            <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
          </button>
        {:else}
          <p class="empty">
            {waterTanks === null ? m.water_tanks_unknown_hint() : m.water_tanks_none_hint()}
          </p>
        {/each}
      </Card>
    </section>
    <Button size="large" variant="secondary" onclick={() => edit(tanks.length)}>
      <span aria-hidden="true" class="i-mdi-plus"></span>
      {m.add_water_tank()}
    </Button>
  </div>
</ScreenScaffold>

<SheetDialog
  {open}
  title={edited?.tank?.name ?? m.add_water_tank()}
  layout="adaptive"
  onClose={() => (open = false)}
>
  {#if edited}
    {@const { index, tank, otherTanks } = edited}
    <WaterTankForm
      {tank}
      {otherTanks}
      unit={units.volume}
      onSave={(newTank) => store(index, newTank)}
      {...tank && { onRemove: () => store(index) }}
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

  .tank {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-5);
    border: 0;
    background: none;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  .tank + .tank {
    border-block-start: 1px solid var(--color-separator);
  }

  .tank:active {
    background: var(--color-control-surface-pressed);
  }

  .tank:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  /* With large text, the capacity moves below the name. */
  .values {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-4);
    min-width: 0;
  }

  .text {
    display: grid;
    flex: 1 1 7rem;
    min-width: 0;
  }

  .name {
    overflow-wrap: anywhere;
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .capacity {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .chevron {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
    line-height: 1;
  }
</style>
