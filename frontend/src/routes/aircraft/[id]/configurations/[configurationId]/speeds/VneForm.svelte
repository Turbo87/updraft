<script lang="ts">
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Vne } from '#lib/protocol/generated/Vne.js';
  import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';

  import { tick, untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { focusNextField, selectText } from '#lib/field-focus.js';
  import IconButton from '#lib/IconButton.svelte';
  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { altitudeQuantity, formatDisplayQuantity, speedQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import { DEFAULT_CONSTANT_VNE_ALTITUDE_METERS, vneTableAltitudes } from './vne-altitudes.js';
  import VneTable from './VneTable.svelte';

  type Props = {
    vne: Vne | null;
    presetVne: Vne | null;
    units: UnitSettings;
    /** Whether the stored values differ from the values of the preset. */
    changed: boolean;
    calculateVneTable: (vne: Vne, altitudesMeters: number[]) => Promise<VneLimit[]>;
    onSave: (vne: Vne | null) => Promise<void>;
  };

  /** One row of the own table. */
  class Row {
    readonly altitude = new QuantityField(altitude);
    readonly speed = new QuantityField(speedQuantity(units.speed));
    altitudeProblem = $state<string>();
    speedProblem = $state<string>();

    get empty(): boolean {
      return this.altitude.text.trim() === '' && this.speed.text.trim() === '';
    }
  }

  let { vne, presetVne, units: currentUnits, changed, calculateVneTable, onSave }: Props = $props();

  const name = $props.id();
  // The fields keep the texts of the pilot when the stored values change.
  const units = untrack(() => currentUnits);
  const altitude = altitudeQuantity(units.altitude);
  const speed = new QuantityField(speedQuantity(units.speed));
  const constantUpTo = new QuantityField(altitude);

  let rows = $state.raw<Row[]>([]);
  let source = $state<'calculated' | 'table'>('calculated');
  /** The texts that Updraft calculated. The pilot has not changed them while they are the same. */
  let calculatedTexts = '';

  let speedProblem = $state<string>();
  let constantUpToProblem = $state<string>();
  let failed = $state(false);
  let pending = $state(false);
  let form = $state<HTMLFormElement>();

  fill(untrack(() => vne));

  /** The values for the calculation, or `null` while a field has no usable number. */
  let calculatedVne = $derived.by<Vne | null>(() => {
    if (speed.value === null || speed.value <= 0 || !validAltitude()) return null;
    return {
      speedMetersPerSecond: speed.value,
      constantUpToMeters: constantUpTo.value,
      table: [],
    };
  });

  function fill(vne: Vne | null): void {
    speed.fill(vne?.speedMetersPerSecond);
    constantUpTo.fill(vne?.constantUpToMeters);
    rows = (vne?.table ?? []).map(({ altitudeMeters, speedMetersPerSecond }) => {
      let row = new Row();
      row.altitude.fill(altitudeMeters);
      row.speed.fill(speedMetersPerSecond);
      return row;
    });
    source = rows.length > 0 ? 'table' : 'calculated';
    speedProblem = undefined;
    constantUpToProblem = undefined;
  }

  function validAltitude(): boolean {
    return constantUpTo.text.trim() === '' || (constantUpTo.value ?? -1) >= 0;
  }

  function texts(): string {
    return JSON.stringify(rows.map((row) => [row.altitude.text, row.speed.text]));
  }

  async function selectSource(value: 'calculated' | 'table'): Promise<void> {
    source = value;
    if (value === 'calculated' || (rows.length > 0 && texts() !== calculatedTexts)) return;
    let limits: VneLimit[] = [];
    try {
      if (calculatedVne) {
        limits = await calculateVneTable(calculatedVne, vneTableAltitudes(units.altitude));
      }
    } catch (error) {
      console.error('Could not calculate VNE for the own table', error);
    }
    rows = limits.map(({ altitudeMeters, speedMetersPerSecond }) => {
      let row = new Row();
      row.altitude.fill(altitudeMeters);
      row.speed.text = String(Math.round(speedMetersPerSecond * speed.quantity.factor));
      return row;
    });
    if (rows.length === 0) rows = [new Row()];
    calculatedTexts = texts();
  }

  async function addRow(): Promise<void> {
    rows = [...rows, new Row()];
    await tick();
    form?.querySelector<HTMLInputElement>('.row:last-of-type input')?.focus();
  }

  /** Returns the own table in ascending order, or `undefined` and shows the problems. */
  function validateTable(): VneLimit[] | undefined {
    let lowest = constantUpTo.value ?? DEFAULT_CONSTANT_VNE_ALTITUDE_METERS;
    let filled = rows.filter((row) => !row.empty);
    for (let [index, row] of filled.entries()) {
      let { value } = row.altitude;
      row.altitudeProblem = undefined;
      if (value === null || value <= lowest) {
        let limit = `${formatDisplayQuantity(lowest, altitude)}\u00a0${altitude.unit}`;
        row.altitudeProblem = m.vne_row_altitude_too_low({ altitude: limit });
      } else if (filled.slice(0, index).some((other) => other.altitude.value === value)) {
        row.altitudeProblem = m.vne_row_altitude_used();
      }
      row.speedProblem = (row.speed.value ?? 0) > 0 ? undefined : m.wing_area_invalid();
    }
    if (filled.some((row) => row.altitudeProblem || row.speedProblem)) return undefined;
    return filled
      .map((row) => ({
        altitudeMeters: row.altitude.value!,
        speedMetersPerSecond: row.speed.value!,
      }))
      .sort((first, second) => first.altitudeMeters - second.altitudeMeters);
  }

  /** Returns the new values, `null` for empty fields, or `undefined` and shows the problems. */
  function validate(): Vne | null | undefined {
    speedProblem = undefined;
    constantUpToProblem = validAltitude() ? undefined : m.vne_altitude_invalid();
    // A new altitude without a speed would get lost.
    let newAltitude = constantUpTo.differsFrom(vne?.constantUpToMeters);
    if (source === 'calculated' && speed.text.trim() === '' && !newAltitude) return null;
    if (speed.value === null || speed.value <= 0) speedProblem = m.wing_area_invalid();
    let table = source === 'table' ? validateTable() : [];
    if (speedProblem || constantUpToProblem || !table) return undefined;
    return {
      speedMetersPerSecond: speed.value!,
      constantUpToMeters: constantUpTo.value,
      table,
    };
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (pending) return;
    let newVne = validate();
    if (newVne === undefined) {
      await tick();
      form?.querySelector<HTMLInputElement>('[aria-invalid=true]')?.focus();
      return;
    }
    pending = true;
    failed = false;
    try {
      await onSave(newVne);
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form bind:this={form} onsubmit={save} onkeydown={focusNextField}>
  <div class="values">
    <TextField
      type="text"
      label={m.vne_up_to_label()}
      unit={altitude.unit}
      placeholder={formatDisplayQuantity(DEFAULT_CONSTANT_VNE_ALTITUDE_METERS, altitude)}
      inputmode="decimal"
      autocomplete="off"
      enterkeyhint="next"
      error={constantUpToProblem}
      onfocus={selectText}
      oninput={() => (constantUpToProblem = undefined)}
      bind:value={constantUpTo.text}
    />
    <TextField
      type="text"
      label={m.speed_label()}
      unit={speed.quantity.unit}
      placeholder={presetVne
        ? formatDisplayQuantity(presetVne.speedMetersPerSecond, speed.quantity)
        : undefined}
      inputmode="decimal"
      autocomplete="off"
      enterkeyhint={source === 'table' ? 'next' : 'done'}
      error={speedProblem}
      onfocus={selectText}
      oninput={() => (speedProblem = undefined)}
      bind:value={speed.text}
    />
  </div>
  <InlineChoiceGroup
    {name}
    legend={m.vne_above_label()}
    options={[
      { value: 'calculated', label: m.vne_calculated() },
      { value: 'table', label: m.vne_own_table() },
    ]}
    value={source}
    onChange={(value) => void selectSource(value)}
  />
  {#if source === 'calculated'}
    {#if calculatedVne}<VneTable vne={calculatedVne} {units} {calculateVneTable} />{/if}
  {:else}
    <div class="rows">
      <div class="row headings" aria-hidden="true">
        <span>{m.altitude_label()} <span class="unit">({altitude.unit})</span></span>
        <span>
          {m.speed_label()} <span class="unit">({speed.quantity.unit})</span>
        </span>
      </div>
      {#each rows as row, index (row)}
        <div class="row">
          <TextField
            type="text"
            label={m.vne_row_altitude_label({ row: index + 1 })}
            labelHidden
            unit={altitude.unit}
            inputmode="decimal"
            autocomplete="off"
            enterkeyhint="next"
            error={row.altitudeProblem}
            onfocus={selectText}
            oninput={() => (row.altitudeProblem = undefined)}
            bind:value={row.altitude.text}
          />
          <TextField
            type="text"
            label={m.vne_row_speed_label({ row: index + 1 })}
            labelHidden
            unit={speed.quantity.unit}
            inputmode="decimal"
            autocomplete="off"
            enterkeyhint={index === rows.length - 1 ? 'done' : 'next'}
            error={row.speedProblem}
            onfocus={selectText}
            oninput={() => (row.speedProblem = undefined)}
            bind:value={row.speed.text}
          />
          <IconButton
            icon="i-mdi-close"
            variant="plain"
            label={m.vne_remove_row({ row: index + 1 })}
            onclick={() => (rows = rows.filter((other) => other !== row))}
          />
        </div>
      {/each}
    </div>
    <Button variant="secondary" onclick={() => void addRow()}>
      <span aria-hidden="true" class="i-mdi-plus"></span>
      {m.vne_add_row()}
    </Button>
  {/if}
  {#if failed}<p class="error" role="alert">{m.change_failed()}</p>{/if}
  <div class="buttons">
    {#if changed}
      <Button size="large" variant="secondary" onclick={() => fill(presetVne)}>
        {m.use_preset_polar()}
      </Button>
    {/if}
    <Button type="submit" size="large" disabled={pending} loading={pending}>{m.save()}</Button>
  </div>
</form>

<style>
  form,
  .rows {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .rows {
    container-type: inline-size;
    gap: var(--space-2);
  }

  .values {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(9rem, 100%), 1fr));
    align-items: start;
    gap: var(--space-4) var(--space-3);
  }

  .row {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr) var(--target-min);
    align-items: start;
    gap: var(--space-2);
  }

  .headings {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  .unit {
    display: none;
  }

  /* With large text, the fields have no space for the units. The headings show them instead. */
  @container (max-width: 17rem) {
    .row {
      --text-field-unit-display: none;
    }

    .unit {
      display: inline;
    }
  }

  .error {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
    font-weight: 500;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .buttons > :global(button) {
    flex: 1 1 auto;
  }
</style>
