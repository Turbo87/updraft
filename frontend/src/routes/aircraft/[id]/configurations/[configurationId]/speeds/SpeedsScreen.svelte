<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Vne } from '#lib/protocol/generated/Vne.js';
  import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';

  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import {
    altitudeQuantity,
    formatDisplayQuantity,
    massQuantity,
    speedQuantity,
  } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import SpeedSymbols from '#lib/SpeedSymbols.svelte';
  import ValueRow from '../ValueRow.svelte';
  import { speedWarning, vneWarning } from './speed-warnings.js';
  import SpeedForm from './SpeedForm.svelte';
  import SpeedMark from './SpeedMark.svelte';
  import SpeedScale from './SpeedScale.svelte';
  import { DEFAULT_CONSTANT_VNE_ALTITUDE_METERS } from './vne-altitudes.js';
  import VneForm from './VneForm.svelte';
  import VneTable from './VneTable.svelte';

  type Props = {
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration below the title. */
    subtitle: string;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    calculateVneTable: (vne: Vne, altitudesMeters: number[]) => Promise<VneLimit[]>;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  type Kind = keyof AircraftSpeeds;

  const LABELS: Record<Kind, () => string> = {
    stallSpeed: m.stall_speed_label,
    minApproach: m.min_approach_speed_label,
    vra: m.vra_label,
    va: m.va_label,
    vne: m.vne_label,
    maxWinchLaunch: m.max_winch_launch_speed_label,
    maxAerotow: m.max_aerotow_speed_label,
    maxLandingGear: m.max_landing_gear_speed_label,
    maxAirbrake: m.max_airbrake_speed_label,
  };
  const MARKED_SPEEDS = ['stallSpeed', 'minApproach', 'vra', 'va'] as const;
  const MAX_SPEEDS = ['maxWinchLaunch', 'maxAerotow', 'maxLandingGear', 'maxAirbrake'] as const;

  let { configuration, subtitle, units, backHref, backLabel, calculateVneTable, onChange }: Props =
    $props();

  const maxHeadingId = $props.id();

  let { speeds, presetSpeeds } = $derived(configuration);

  /** The speed in the sheet. The sheet still shows it while it closes. */
  let edited = $state<Kind>('stallSpeed');
  let open = $state(false);

  /** Returns the speed in m/s that a row shows. */
  function speedOf(speeds: AircraftSpeeds, kind: Kind): number | null {
    if (kind === 'stallSpeed' || kind === 'vne') return speeds[kind]?.speedMetersPerSecond ?? null;
    return kind === 'va' ? (speeds.va ?? speeds.vra) : speeds[kind];
  }

  function speedText(speed: number | null): string {
    if (speed === null) return m.speed_missing();
    let quantity = speedQuantity(units.speed);
    return `${formatDisplayQuantity(speed, quantity)}\u00a0${quantity.unit}`;
  }

  function detail(kind: Kind): string | undefined {
    if (kind === 'stallSpeed' && speeds.stallSpeed?.massKilograms != null) {
      let quantity = massQuantity(units.mass);
      let mass = formatDisplayQuantity(speeds.stallSpeed.massKilograms, quantity);
      return m.stall_speed_mass({ mass: `${mass}\u00a0${quantity.unit}` });
    }
    if (kind === 'va' && speeds.va === null && speeds.vra !== null) return m.va_same_as_vra();
    if (kind === 'vne' && speeds.vne) {
      let quantity = altitudeQuantity(units.altitude);
      let constantUpTo = speeds.vne.constantUpToMeters ?? DEFAULT_CONSTANT_VNE_ALTITUDE_METERS;
      let altitude = `${formatDisplayQuantity(constantUpTo, quantity)}\u00a0${quantity.unit}`;
      return m.vne_up_to({ altitude });
    }
    return undefined;
  }

  function warning(kind: Kind): string | undefined {
    if (kind !== 'vne') return speedWarning(speeds, kind);
    return speeds.vne ? vneWarning(speeds.vne) : undefined;
  }

  function isMaxSpeed(kind: Kind): boolean {
    return MAX_SPEEDS.some((other) => other === kind);
  }

  /** Returns whether the pilot entered the values, and not the preset. */
  function isOwn(kind: Kind): boolean {
    return speeds[kind] !== null && ownValue(kind, speeds[kind]) !== null;
  }

  function differsFromPreset(kind: Kind): boolean {
    return presetSpeeds[kind] !== null && isOwn(kind);
  }

  function edit(kind: Kind): void {
    edited = kind;
    open = true;
  }

  async function save(change: AircraftChange): Promise<void> {
    await onChange(change);
    open = false;
  }

  /** Returns `null` for the value of the preset, so that later versions can correct it. */
  function ownValue<T>(kind: Kind, value: T | null): T | null {
    return JSON.stringify(value) === JSON.stringify(presetSpeeds[kind]) ? null : value;
  }

  function speedChange(
    kind: Exclude<Kind, 'vne'>,
    speed: number | null,
    mass: number | null,
  ): AircraftChange {
    let configurationId = configuration.id;
    if (kind !== 'stallSpeed') {
      return { type: 'speed', configurationId, kind, speed: ownValue(kind, speed) };
    }
    let stallSpeed = speed === null ? null : { speedMetersPerSecond: speed, massKilograms: mass };
    return {
      type: 'stallSpeed',
      configurationId,
      stallSpeed: ownValue(kind, stallSpeed),
    };
  }

  function vneChange(vne: Vne | null): AircraftChange {
    return { type: 'vne', configurationId: configuration.id, vne: ownValue('vne', vne) };
  }
</script>

{#snippet symbols(text: string)}<SpeedSymbols {text} />{/snippet}

{#snippet row(kind: Kind)}
  {let label = $derived(LABELS[kind]())}
  {#snippet mark()}<SpeedMark {kind} />{/snippet}
  <ValueRow
    {...!isMaxSpeed(kind) && { mark }}
    {label}
    detail={detail(kind)}
    warning={warning(kind)}
    formatText={symbols}
    value={speedText(speedOf(speeds, kind))}
    onclick={() => edit(kind)}
    own={isOwn(kind)}
  />
{/snippet}

<ScreenScaffold {backHref} {backLabel} title={m.speeds_heading()} {subtitle}>
  <div class="sections">
    {#if configuration.presetPolar === null && configuration.presetConfigurationId !== null}
      <p class="hint">{m.preset_unknown_hint()}</p>
    {/if}
    <Card>
      <div class="scale"><SpeedScale {speeds} unit={units.speed} /></div>
      {#each MARKED_SPEEDS as kind (kind)}{@render row(kind)}{/each}
    </Card>
    <section aria-labelledby={maxHeadingId}>
      <h2 id={maxHeadingId}>{m.max_speeds_heading()}</h2>
      <div class="cards">
        <Card>
          {@render row('vne')}
          {#if speeds.vne}
            <div class={['table', { own: isOwn('vne') }]}>
              <VneTable vne={speeds.vne} {units} {calculateVneTable} />
            </div>
          {/if}
        </Card>
        <Card>
          {#each MAX_SPEEDS as kind (kind)}{@render row(kind)}{/each}
        </Card>
      </div>
    </section>
  </div>
</ScreenScaffold>

<SheetDialog
  {open}
  title={LABELS[edited]()}
  formatTitle={symbols}
  layout="adaptive"
  onClose={() => (open = false)}
>
  {#if edited === 'vne'}
    <VneForm
      vne={speeds.vne}
      presetVne={presetSpeeds.vne}
      changed={differsFromPreset('vne')}
      {units}
      {calculateVneTable}
      onSave={(vne) => save(vneChange(vne))}
    />
  {:else}
    {let kind = $derived(edited)}
    <SpeedForm
      label={LABELS[kind]()}
      speed={kind === 'va' ? speeds.va : speedOf(speeds, kind)}
      fallback={speedOf(presetSpeeds, kind) ?? (kind === 'va' ? speeds.vra : null)}
      {...kind === 'stallSpeed' && { mass: speeds.stallSpeed?.massKilograms ?? null }}
      {units}
      {...differsFromPreset(kind) && {
        preset: {
          speed: speedOf(presetSpeeds, kind)!,
          mass: presetSpeeds.stallSpeed?.massKilograms ?? null,
        },
      }}
      onSave={(speed, mass) => save(speedChange(kind, speed, mass))}
    />
  {/if}
</SheetDialog>

<style>
  .sections,
  .cards {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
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
    font: var(--text-row-detail);
  }

  .hint {
    color: var(--color-text-muted);
  }

  .scale:not(:empty),
  .table:not(:empty) {
    padding: var(--space-3) var(--space-5);
  }

  .scale:not(:empty) {
    padding-inline: 0;
    border-block-end: 1px solid var(--color-separator);
  }

  .table:not(.own) {
    color: var(--color-text-muted);
  }

  .table:not(:empty) {
    border-block-start: 1px solid var(--color-separator);
  }
</style>
