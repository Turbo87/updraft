<!--
@component
The sheet that changes MC with its automatic mode, bugs, and the water. Its header shows the figures that
follow from them: the speed to fly (STF), the glide ratio (L/D), and the wing loading (Load).
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { formatRemainingDumpTime } from '#lib/dump-time.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import {
    formatDisplayNumber,
    formatDisplayQuantity,
    formatQuantity,
    macCreadyQuantity,
    wingLoadingQuantity,
  } from '#lib/quantity.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import StepButtons from '#lib/StepButtons.svelte';
  import TankRow from '#lib/TankRow.svelte';
  import TotalWaterBar from '#lib/TotalWaterBar.svelte';
  import { convertSpeed } from '#lib/units.js';

  type Props = {
    performance: PublishedGlidePerformance;
    units: UnitSettings;
    /** Sets MC in m/s, which also turns its automatic mode off. Rejects if the change failed. */
    setMacCready: (metersPerSecond: number) => Promise<void>;
    /** Turns the automatic mode of MC on. Rejects if the change failed. */
    useAutomaticMacCready: () => Promise<void>;
    /** Sets the bugs in percent. Rejects if the change failed. */
    setBugs: (percent: number) => Promise<void>;
    /** Sets the water in all tanks together. See `TotalWaterBar`. */
    setWater: ComponentProps<typeof TotalWaterBar>['setWater'];
    /** Sets the water in the tank with this name, in liters. Rejects if the change failed. */
    setTankWater: (tank: string, liters: number) => Promise<void>;
    /** Starts or stops the water dump. Rejects if the change failed. */
    setWaterDump: (running: boolean) => Promise<void>;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Runs after the close button. */
    onClose: () => void;
  };

  let {
    performance,
    units,
    setMacCready,
    useAutomaticMacCready,
    setBugs,
    setWater,
    setTankWater,
    setWaterDump,
    onCoveredArea,
    onClose,
  }: Props = $props();

  /** The small and the large step of MC in the display unit. */
  const MAC_CREADY_STEPS = { 'm/s': [0.1, 0.5], kt: [0.2, 1], 'ft/min': [20, 100] };
  const BUGS_STEP = 5;
  const MAX_BUGS = 50;

  const macCready = new SelectedValue(
    () => performance.macCready,
    (value) => setMacCready(value),
  );
  const automatic = $derived(performance.macCreadySource !== 'manual');
  let automaticPending = $state(false);
  let automaticFailed = $state(false);
  const bugs = new SelectedValue(
    () => performance.bugs,
    (value) => setBugs(value),
  );

  let tanksOpen = $state(false);
  const dump = $derived(performance.dump);
  let dumpFailed = $state(false);

  const macCreadyUnit = $derived(macCreadyQuantity(units.verticalSpeed));
  const macCreadySteps = $derived.by(() => {
    let [small, large] = MAC_CREADY_STEPS[units.verticalSpeed];
    return [-large, -small, small, large];
  });

  const speedToFly = $derived(performance.speedToFlyMetersPerSecond);
  const wingLoading = $derived(performance.wingLoadingKilogramsPerSquareMeter);
  const wingLoadingUnit = $derived(wingLoadingQuantity(units.wingLoading));

  /** Counts from the displayed value, so that the steps stay on round numbers. */
  function stepMacCready(step: number) {
    let { factor, decimals } = macCreadyUnit;
    let value = Math.max(0, Number(formatQuantity(macCready.shown, macCreadyUnit)) + step);
    void macCready.select(Number(value.toFixed(decimals.max)) / factor);
  }

  async function toggleAutomatic() {
    automaticPending = true;
    automaticFailed = false;
    try {
      await (automatic ? setMacCready(macCready.shown) : useAutomaticMacCready());
    } catch {
      automaticFailed = true;
    } finally {
      automaticPending = false;
    }
  }

  function stepBugs(step: number) {
    void bugs.select(Math.min(MAX_BUGS, Math.max(0, bugs.shown + step)));
  }

  async function toggleDump() {
    dumpFailed = false;
    try {
      await setWaterDump(!dump?.running);
    } catch {
      dumpFailed = true;
    }
  }

  function stepLabel(name: string, unit: string): (step: number) => string {
    return (step) => {
      let text = `${formatDisplayNumber(Math.abs(step), { min: 0, max: 1 })} ${unit}`;
      return step > 0
        ? m.value_increase({ name, step: text })
        : m.value_decrease({ name, step: text });
    };
  }
</script>

{#snippet figure(name: string, value: string | null, unit: string | null)}
  <div>
    <dt>{name}</dt>
    <dd>
      <!-- Without a unit, the name moves beside the value in the compact header. -->
      {#if !unit}<small class="inline-name" aria-hidden="true">{name}</small>{/if}{value ?? '–'}
      {#if value && unit}<small>{unit}</small>{/if}
    </dd>
  </div>
{/snippet}

{#snippet reading(name: string, value: string, unit: string)}
  <div class="reading">
    <span class="name">{name}</span>
    <span aria-live="polite"><strong>{value}</strong> <small>{unit}</small></span>
  </div>
{/snippet}

<MapSheet label={m.performance_heading()} {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <!-- The content has the space below the header, so that it does not touch the line. -->
    <SheetHeader compact {onClose}>
      <dl class={{ compact }}>
        {@render figure(
          'STF',
          speedToFly === null ? null : convertSpeed(speedToFly, units.speed).toFixed(0),
          units.speed,
        )}
        {@render figure('L/D', performance.glideRatio?.toFixed(0) ?? null, null)}
        {@render figure(
          'Load',
          wingLoading === null ? null : formatDisplayQuantity(wingLoading, wingLoadingUnit),
          wingLoadingUnit.unit,
        )}
      </dl>
    </SheetHeader>
  {/snippet}
  <div class="content">
    <div class="row">
      <div class={['mac-cready', { automatic, 'long-unit': macCreadyUnit.unit === 'ft/min' }]}>
        <!-- The switch is behind the value, so that assistive technology still reads the value. -->
        <button
          type="button"
          role="switch"
          aria-label={m.mc_automatic()}
          aria-checked={automatic}
          disabled={automaticPending}
          onclick={toggleAutomatic}
        ></button>
        {@render reading(
          'MC',
          formatDisplayQuantity(macCready.shown, macCreadyUnit),
          macCreadyUnit.unit,
        )}
        <span class="mode" aria-hidden="true">{automatic ? 'Auto' : m.mc_manual()}</span>
      </div>
      <div class="steps">
        <StepButtons
          steps={macCreadySteps}
          label={stepLabel('MC', macCreadyUnit.unit)}
          atMin={macCready.shown <= 0}
          atMax={false}
          onStep={stepMacCready}
        />
      </div>
    </div>
    {#if macCready.failed || automaticFailed}<p class="error" role="alert">
        {m.mc_save_failed()}
      </p>{/if}
    <div class="row">
      {@render reading(m.bugs_label(), bugs.shown.toFixed(0), '%')}
      <div class="steps">
        <StepButtons
          steps={[-BUGS_STEP, BUGS_STEP]}
          label={stepLabel(m.bugs_label(), '%')}
          atMin={bugs.shown <= 0}
          atMax={bugs.shown >= MAX_BUGS}
          onStep={stepBugs}
        />
      </div>
    </div>
    {#if bugs.failed}<p class="error" role="alert">{m.bugs_save_failed()}</p>{/if}
    {#if performance.water.length > 0}
      <TotalWaterBar tanks={performance.water} unit={units.volume} {setWater} />
    {/if}
    <!-- With one tank, the bar above already changes this tank. -->
    {#if performance.water.length > 1 || dump}
      <div class="actions">
        {#if performance.water.length > 1}
          <button type="button" aria-expanded={tanksOpen} onclick={() => (tanksOpen = !tanksOpen)}>
            {m.each_water_tank()}
            <span aria-hidden="true" class={tanksOpen ? 'i-mdi-chevron-up' : 'i-mdi-chevron-down'}
            ></span>
          </button>
        {/if}
        {#if dump}
          {let { running, remainingSeconds } = $derived(dump)}
          <button
            class={running ? 'stop' : 'dump'}
            type="button"
            disabled={!running && remainingSeconds === 0}
            onclick={toggleDump}
          >
            <span aria-hidden="true" class={running ? 'i-mdi-stop' : 'i-mdi-water-minus'}></span>
            {running ? m.water_dump_stop() : m.water_dump_start()}
            {#if running || remainingSeconds > 0}
              <small>{formatRemainingDumpTime(remainingSeconds)}</small>
            {/if}
          </button>
        {/if}
      </div>
      {#if dumpFailed}<p class="error" role="alert">{m.water_dump_failed()}</p>{/if}
      {#if tanksOpen}
        <ul {@attach (list) => list.scrollIntoView({ block: 'nearest' })}>
          {#each performance.water as tank (tank.name)}
            <li>
              <TankRow
                {tank}
                unit={units.volume}
                setLiters={(liters) => setTankWater(tank.name, liters)}
              />
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </div>
</MapSheet>

<style>
  /* With large text, the figures wrap. */
  dl {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    justify-content: space-between;
    column-gap: var(--space-2);
    min-width: 0;
    margin: 0;
    white-space: nowrap;
  }

  dt {
    max-height: 1.1em;
    overflow: hidden;
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1.1 var(--font-ui);
    transition:
      max-height var(--duration-base) var(--ease-standard),
      opacity var(--duration-base) var(--ease-standard);
  }

  .compact dt {
    max-height: 0;
    opacity: 0;
  }

  dd {
    margin: 0;
    font: 700 1.625rem / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    transition: font-size var(--duration-base) var(--ease-standard);
  }

  small {
    color: var(--color-text-muted);
    font: 600 0.875rem / 1 var(--font-numeric);
  }

  .compact dd {
    font-size: 1.375rem;
  }

  .inline-name {
    display: inline-block;
    max-width: 0;
    overflow: hidden;
    opacity: 0;
    transition:
      max-width var(--duration-base) var(--ease-standard),
      margin var(--duration-base) var(--ease-standard),
      opacity var(--duration-base) var(--ease-standard);
  }

  .compact .inline-name {
    max-width: 2.5em;
    margin-inline-end: var(--space-1);
    opacity: 1;
  }

  .content {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-2) var(--space-4) var(--space-4);
  }

  /* With large text, the buttons wrap below the value. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .steps {
    flex: 1 1 9.5rem;
  }

  /* The tile is as high as the step buttons. Its value is in line with the value of the bugs. */
  .mac-cready {
    --tile-padding: 0.375rem;

    position: relative;
    display: grid;
    flex: 0 0 calc(6.25rem + var(--tile-padding));
    align-content: center;
    height: 4rem;
    margin-inline-start: calc(-1 * var(--tile-padding));
    padding-inline: var(--tile-padding);
  }

  .mac-cready button {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    cursor: pointer;
    touch-action: manipulation;
  }

  .mac-cready button:active {
    background: var(--color-action-secondary-surface-pressed);
  }

  .mac-cready button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .mac-cready button:disabled {
    cursor: wait;
  }

  .automatic {
    color: var(--color-action-primary-text);
  }

  .automatic button {
    background: var(--color-action-primary-surface);
  }

  .automatic button:active {
    background: light-dark(var(--color-blue-600), var(--color-blue-300));
  }

  .mac-cready .reading,
  .mode {
    z-index: 1;
    grid-area: 1 / 1;
    pointer-events: none;
  }

  /* The line is as high as the line of the name. */
  .mode {
    justify-self: end;
    font: 600 0.9375rem / 1.16875rem var(--font-ui);
  }

  .reading {
    display: grid;
    flex: 0 0 6.25rem;
    white-space: nowrap;
  }

  .name {
    font: 700 1.0625rem / 1.1 var(--font-ui);
  }

  .reading strong {
    font: 700 2.5rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .reading small {
    font-size: 1.125rem;
  }

  .mac-cready small {
    color: inherit;
  }

  .long-unit strong {
    font-size: 2.125rem;
  }

  .long-unit small {
    font-size: 0.875rem;
  }

  /* With large text, the buttons wrap. */
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .actions button {
    display: flex;
    flex: 1 0 0;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-width: max-content;
    min-height: 3rem;
    padding: 0 var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    font: var(--text-button-large);
    cursor: pointer;
    touch-action: manipulation;
  }

  .actions button:active {
    background: var(--color-action-secondary-surface-pressed);
  }

  .actions button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .actions span {
    font-size: 1.5rem;
  }

  .actions small {
    color: inherit;
    font-size: 1.125rem;
    font-variant-numeric: tabular-nums;
  }

  .actions .dump {
    background: var(--color-action-primary-surface);
    color: var(--color-action-primary-text);
  }

  .actions .dump:active {
    background: light-dark(var(--color-blue-600), var(--color-blue-300));
  }

  .actions .dump:disabled {
    background: var(--color-disabled-surface);
    color: var(--color-disabled-text);
    cursor: default;
  }

  .actions .stop,
  .actions .stop:active {
    background: var(--color-warning-surface);
    color: var(--color-warning-text);
  }

  ul {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .error {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  /* The layout of a phone in landscape has little height. */
  @media (orientation: landscape) and (max-height: 36rem) {
    .content {
      gap: var(--space-2);
      padding-bottom: var(--space-3);
    }

    .mac-cready {
      height: 3.5rem;
    }

    .reading strong {
      font-size: 2.125rem;
    }
  }
</style>
