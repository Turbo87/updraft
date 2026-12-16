<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaterTank } from '#lib/protocol/generated/WaterTank.js';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import { formatDumpTime } from '#lib/dump-time.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, volumeQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import { waterTanksSummary } from '../../../../configuration-label.js';
  import ValueRow from '../ValueRow.svelte';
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

  function capacityText({ capacityLiters }: WaterTank): string {
    return `${formatDisplayQuantity(capacityLiters, quantity)}\u00a0${quantity.unit}`;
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
          <ValueRow
            label={tank.name}
            detail={dumpText(tank)}
            value={capacityText(tank)}
            onclick={() => edit(index)}
          />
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
</style>
