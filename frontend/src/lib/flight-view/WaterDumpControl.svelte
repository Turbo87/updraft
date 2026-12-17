<!--
@component
Shows the remaining water and Stop on the map during a water dump. A tap beside Stop opens
the performance sheet.
-->

<script lang="ts">
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';

  import { resolve } from '$app/paths';

  import { formatRemainingDumpTime } from '#lib/dump-time.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatTankVolume } from '#lib/tank-volume.js';

  type Props = {
    performance: PublishedGlidePerformance;
    unit: VolumeUnit;
    /** Starts or stops the dump. Rejects if the change failed. */
    setWaterDump: (running: boolean) => Promise<void>;
    onOpenPerformance: () => void;
  };

  let { performance, unit, setWaterDump, onOpenPerformance }: Props = $props();

  const dump = $derived(performance.dump?.running ? performance.dump : null);
  const liters = $derived(performance.water.reduce((total, tank) => total + tank.liters, 0));
  const capacity = $derived(
    performance.water.reduce((total, tank) => total + tank.capacityLiters, 0),
  );
  const water = $derived(`${formatTankVolume(liters, capacity, unit)} ${unit}`);
  /** The water with full tanks. The control reserves its width, so that it does not shrink. */
  const fullWater = $derived(`${formatTankVolume(capacity, capacity, unit)} ${unit}`);
  const time = $derived(dump && `${formatRemainingDumpTime(dump.remainingSeconds)} min`);
  let failed = $state(false);

  function openPerformance(event: MouseEvent) {
    event.preventDefault();
    onOpenPerformance();
  }

  async function stop() {
    failed = false;
    try {
      await setWaterDump(false);
    } catch {
      failed = true;
    }
  }
</script>

{#if dump}
  <div class="dump">
    {#if failed}<p role="alert">{m.water_dump_failed()}</p>{/if}
    <div class="control">
      <a
        href={resolve('/(control-sheet)/performance')}
        aria-label={`${m.performance_heading()}: ${water}, ${time}`}
        onclick={openPerformance}
      >
        <span class="water" data-full={fullWater}>{water}</span>
        <span class="time">{time}</span>
      </a>
      <button type="button" onclick={stop}>
        <span aria-hidden="true" class="i-mdi-stop"></span>{m.water_dump_stop()}
      </button>
    </div>
  </div>
{/if}

<style>
  .dump {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    min-width: 0;
  }

  p {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  /* With large text, Stop wraps below the water. */
  .control {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-height: 4.5rem;
    padding: var(--space-2);
    border-radius: var(--radius-card);
    background: var(--color-warning-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-warning-text);
    white-space: nowrap;
  }

  a {
    display: grid;
    margin-inline: var(--space-2);
    color: inherit;
    text-decoration: none;
    text-align: center;
    touch-action: manipulation;
  }

  /* The link covers the complete control except Stop. */
  a::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: var(--radius-card);
  }

  a:focus-visible {
    outline: none;
  }

  a:focus-visible::after,
  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .water {
    font: 700 1.625rem / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .water::after {
    content: attr(data-full);
    display: block;
    height: 0;
    visibility: hidden;
  }

  .time {
    font: 600 1rem / 1.25 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    height: 3.5rem;
    padding: 0 var(--space-4) 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-slate-900);
    color: var(--color-white);
    font: 700 1.25rem / 1 var(--font-ui);
    cursor: pointer;
    touch-action: manipulation;
  }

  button:active {
    background: var(--color-slate-700);
  }

  button span {
    font-size: 1.5rem;
  }
</style>
