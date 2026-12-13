<script lang="ts">
  import type { AircraftPresetOption } from '#lib/protocol/generated/AircraftPresetOption.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';

  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';

  import Button from './Button.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';
  import { convertAltitude } from './units';

  type Props = {
    aircraft: PublishedAircraftProfiles | null;
    getPresets: () => Promise<AircraftPresetOption[]>;
    setPreset: (presetId: string, configurationId: string) => Promise<void>;
    arrivalReserve: number;
    altitudeUnit: AltitudeUnit;
    setArrivalReserve: (reserve: number) => Promise<void>;
  };

  let { aircraft, getPresets, setPreset, arrivalReserve, altitudeUnit, setArrivalReserve }: Props =
    $props();

  let presets = $state.raw<AircraftPresetOption[] | null>(null);
  /** The index of the active configuration in `presets`, or -1 for an unknown preset. */
  let activeIndex = $derived.by(() => {
    let active = aircraft?.aircraft.find(({ id }) => id === aircraft.activeAircraftId);
    let configuration = active?.configurations.find(
      ({ id }) => id === aircraft?.activeConfigurationId,
    );
    return (
      presets?.findIndex(
        ({ presetId, configurationId }) =>
          presetId === active?.presetId && configurationId === configuration?.presetConfigurationId,
      ) ?? -1
    );
  });
  let loadingFailed = $state(false);
  let saving = $state(false);
  let saveFailed = $state(false);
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

  onMount(() => {
    void loadPresets();
  });

  async function loadPresets() {
    loadingFailed = false;
    try {
      presets = await getPresets();
    } catch {
      loadingFailed = true;
    }
  }

  async function selectPreset(event: Event & { currentTarget: HTMLSelectElement }) {
    let select = event.currentTarget;
    let preset = presets?.[select.selectedIndex];
    if (!preset) return;
    saving = true;
    saveFailed = false;
    try {
      await setPreset(preset.presetId, preset.configurationId);
    } catch {
      saveFailed = true;
    } finally {
      select.selectedIndex = activeIndex;
      saving = false;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.glide_heading()}
>
  {#if loadingFailed}
    <p role="alert">{m.polars_load_failed()}</p>
    <Button onclick={loadPresets}>{m.retry()}</Button>
  {:else if presets}
    <label>
      <span>{m.polar_label()}</span>
      <select value={activeIndex} disabled={saving} onchange={selectPreset}>
        {#each presets as { name }, index (index)}
          <option value={index}>{name}</option>
        {/each}
      </select>
    </label>
    {#if saveFailed}<p role="alert">{m.polar_save_failed()}</p>{/if}
  {:else}
    <p role="status">{m.polars_loading()}</p>
  {/if}
  <label class="reserve">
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
  .reserve {
    margin-top: var(--space-6);
  }
  select,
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
  select:focus-visible,
  input:focus-visible {
    outline: 2px solid var(--color-focus-ring);
  }
</style>
