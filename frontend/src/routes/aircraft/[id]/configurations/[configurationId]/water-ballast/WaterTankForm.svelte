<script lang="ts">
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
  import type { WaterTank } from '#lib/protocol/generated/WaterTank.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatQuantity, parseQuantity, volumeQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import { completeDumpTime, formatDumpTime, parseDumpTime } from './dump-time.js';

  type Props = {
    /** The stored tank, or `undefined` for a new tank. */
    tank?: WaterTank;
    otherTanks: WaterTank[];
    unit: VolumeUnit;
    onSave: (tank: WaterTank) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { tank, otherTanks, unit, onSave, onRemove }: Props = $props();

  let quantity = $derived(volumeQuantity(unit));

  // The fields keep the texts of the pilot when the stored tank changes.
  const initial = untrack(() => {
    let time = tank?.dump?.timeSeconds ?? null;
    return {
      name: tank?.name ?? '',
      capacity: tank ? formatQuantity(tank.capacityLiters, quantity) : '',
      canDump: !tank || tank.dump !== null,
      dumpTime: time === null ? '' : formatDumpTime(time),
    };
  });

  let name = $state(initial.name);
  let capacity = $state(initial.capacity);
  let canDump = $state(initial.canDump);
  let dumpTime = $state(initial.dumpTime);

  let nameProblem = $state<string>();
  let capacityProblem = $state<string>();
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

    // The rounded text of another unit must not change the stored capacity.
    let capacityLiters =
      tank && capacity === initial.capacity
        ? tank.capacityLiters
        : (parseQuantity(capacity, quantity) ?? 0);
    capacityProblem = capacityLiters > 0 ? undefined : m.wing_area_invalid();

    if (nameProblem || capacityProblem) return undefined;
    let dump = canDump ? { timeSeconds: parseDumpTime(dumpTime) } : null;
    return { name: newName, capacityLiters, dump };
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

  /** Enter goes to the next text field, and submits the form on the last one. */
  function leaveField(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || !(event.currentTarget instanceof HTMLElement)) return;
    let fields = [...event.currentTarget.querySelectorAll<HTMLInputElement>('input[type=text]')];
    let index = fields.findIndex((field) => field === event.target);
    let next = index < 0 ? undefined : fields[index + 1];
    if (!next) return;
    event.preventDefault();
    next.focus();
  }

  function selectText(event: FocusEvent & { currentTarget: HTMLInputElement }): void {
    event.currentTarget.select();
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={leaveField}>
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
    unit={quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint={canDump ? 'next' : 'done'}
    error={capacityProblem}
    onfocus={selectText}
    oninput={() => (capacityProblem = undefined)}
    bind:value={capacity}
  />
  <label class="switch">
    <span>{m.water_tank_dump_label()}</span>
    <input type="checkbox" role="switch" bind:checked={canDump} />
  </label>
  {#if canDump}
    <TextField
      type="text"
      label={m.water_tank_time_label()}
      unit="min"
      placeholder="0:00"
      inputmode="numeric"
      autocomplete="off"
      enterkeyhint="done"
      onfocus={selectText}
      bind:value={() => dumpTime, (text) => (dumpTime = completeDumpTime(text))}
    />
  {/if}
  {#if failed}<p class="error" role="alert">{m.aircraft_change_failed()}</p>{/if}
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

  .switch input {
    flex: 0 0 auto;
    width: 1.5rem;
    height: 1.5rem;
    margin: 0;
    accent-color: var(--color-focus-ring);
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
