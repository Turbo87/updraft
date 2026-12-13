<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

  import { resolve } from '$app/paths';

  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';
  import { convertAltitude } from './units';

  type Props = {
    arrivalReserve: number;
    altitudeUnit: AltitudeUnit;
    setArrivalReserve: (reserve: number) => Promise<void>;
  };

  let { arrivalReserve, altitudeUnit, setArrivalReserve }: Props = $props();

  let reserveSaving = $state(false);
  let reserveError = $state<'invalid' | 'failed' | null>(null);
  let displayedReserve = $derived(convertAltitude(arrivalReserve, altitudeUnit).toFixed(0));

  async function changeReserve(event: Event & { currentTarget: HTMLInputElement }) {
    let input = event.currentTarget;
    let reserve = input.valueAsNumber / convertAltitude(1, altitudeUnit);
    if (!Number.isFinite(reserve) || reserve < 0) {
      reserveError = 'invalid';
      return;
    }
    reserveSaving = true;
    reserveError = null;
    try {
      await setArrivalReserve(reserve);
    } catch {
      reserveError = 'failed';
    } finally {
      input.value = displayedReserve;
      reserveSaving = false;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.glide_heading()}
>
  <label>
    <span>{m.arrival_reserve_label()} ({altitudeUnit})</span>
    <input
      type="number"
      min="0"
      step="any"
      value={displayedReserve}
      disabled={reserveSaving}
      aria-invalid={reserveError ? 'true' : undefined}
      onchange={changeReserve}
    />
  </label>
  {#if reserveError}
    <p role="alert">
      {reserveError === 'invalid' ? m.arrival_reserve_invalid() : m.arrival_reserve_save_failed()}
    </p>
  {/if}
</ScreenScaffold>

<style>
  label {
    display: grid;
    gap: var(--space-2);
  }
  label span {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--target-min);
    padding-inline: 0.875rem;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
    color: var(--color-text);
    font: var(--text-input);
  }
  input:focus-visible {
    outline: 2px solid var(--color-focus-ring);
  }
</style>
