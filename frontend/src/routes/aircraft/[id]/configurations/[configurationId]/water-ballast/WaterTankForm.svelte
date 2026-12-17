<script lang="ts">
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaterTank } from '#lib/protocol/generated/WaterTank.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import Checkbox from '#lib/Checkbox.svelte';
  import { completeDumpTime, formatDumpTime, parseDumpTime } from '#lib/dump-time.js';
  import { focusNextField, selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { centerOfGravityQuantity, volumeQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import ArmField from '../../../ArmField.svelte';

  type Props = {
    /** The stored tank, or `undefined` for a new tank. */
    tank?: WaterTank;
    otherTanks: WaterTank[];
    units: UnitSettings;
    onSave: (tank: WaterTank) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { tank, otherTanks, units, onSave, onRemove }: Props = $props();

  // The fields keep the texts of the pilot when the stored tank changes.
  const initial = untrack(() => {
    let time = tank?.dump?.timeSeconds ?? null;
    return {
      name: tank?.name ?? '',
      canDump: !tank || tank.dump !== null,
      dumpTime: time === null ? '' : formatDumpTime(time),
    };
  });

  let name = $state(initial.name);
  const capacity = untrack(() => new QuantityField(volumeQuantity(units.volume)));
  capacity.fill(untrack(() => tank?.capacityLiters));
  const arm = untrack(() => new QuantityField(centerOfGravityQuantity(units.centerOfGravity)));
  arm.fill(untrack(() => tank?.armMeters));
  let canDump = $state(initial.canDump);
  let dumpTime = $state(initial.dumpTime);

  let nameProblem = $state<string>();
  let capacityProblem = $state<string>();
  let armProblem = $state<string>();
  let failed = $state(false);
  let pending = $state<'save' | 'remove'>();

  /** Returns the tank, or `undefined` and shows the problems if a value is missing or wrong. */
  function validate(): WaterTank | undefined {
    let newName = name.trim();
    let key = newName.toLowerCase();
    nameProblem = undefined;
    if (!newName) nameProblem = m.configuration_name_missing();
    else if (otherTanks.some((other) => other.name.trim().toLowerCase() === key)) {
      nameProblem = m.water_tank_name_used();
    }

    let capacityLiters = capacity.value ?? 0;
    capacityProblem = capacityLiters > 0 ? undefined : m.wing_area_invalid();

    armProblem = arm.text.trim() && arm.value === null ? m.arm_invalid() : undefined;

    if (nameProblem || capacityProblem || armProblem) return undefined;
    let dump = canDump ? { timeSeconds: parseDumpTime(dumpTime) } : null;
    return { name: newName, capacityLiters, dump, armMeters: arm.value };
  }

  async function run(action: 'save' | 'remove', change: () => Promise<void>): Promise<void> {
    if (pending) return;
    pending = action;
    failed = false;
    try {
      await change();
    } catch {
      failed = true;
    } finally {
      pending = undefined;
    }
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    let newTank = validate();
    if (newTank) void run('save', () => onSave(newTank));
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={focusNextField}>
  <TextField
    type="text"
    label={m.water_tank_name_label()}
    autocomplete="off"
    enterkeyhint="next"
    error={nameProblem}
    oninput={() => (nameProblem = undefined)}
    bind:value={name}
  />
  <TextField
    type="text"
    label={m.water_tank_capacity_label()}
    unit={capacity.quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    error={capacityProblem}
    onfocus={selectText}
    oninput={() => (capacityProblem = undefined)}
    bind:value={capacity.text}
  />
  <label class="switch">
    <span>{m.water_tank_dump_label()}</span>
    <Checkbox checked={canDump} onchange={(event) => (canDump = event.currentTarget.checked)} />
  </label>
  {#if canDump}
    <TextField
      type="text"
      label={m.water_tank_time_label()}
      unit="min"
      placeholder="0:00"
      inputmode="numeric"
      autocomplete="off"
      enterkeyhint="next"
      onfocus={selectText}
      bind:value={() => dumpTime, (text) => (dumpTime = completeDumpTime(text))}
    />
  {/if}
  <ArmField {arm} error={armProblem} oninput={() => (armProblem = undefined)} />
  {#if failed}<p class="error" role="alert">{m.change_failed()}</p>{/if}
  <div class="buttons">
    {#if onRemove}
      <Button
        size="large"
        variant="destructive-outline"
        disabled={pending !== undefined}
        loading={pending === 'remove'}
        onclick={() => void run('remove', onRemove)}
      >
        {m.remove_water_tank()}
      </Button>
    {/if}
    <Button
      type="submit"
      size="large"
      disabled={pending !== undefined}
      loading={pending === 'save'}
    >
      {m.save()}
    </Button>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .switch {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--target-min);
    font: var(--text-row-label);
    cursor: pointer;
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
