<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { Equipment } from '#lib/protocol/generated/Equipment.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { TrimBallast } from '#lib/protocol/generated/TrimBallast.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Quantity } from '#lib/quantity.js';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { centerOfGravityQuantity, formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import ValueRow from '../configurations/[configurationId]/ValueRow.svelte';
  import EquipmentForm from './EquipmentForm.svelte';
  import TrimBallastForm from './TrimBallastForm.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  /** The item in the sheet, or no item for a new one. */
  type Edited = { index: number; otherNames: string[] } & (
    { type: 'equipment'; item?: Equipment } | { type: 'trimBallast'; ballast?: TrimBallast }
  );

  let { aircraft, units, backHref, backLabel, onChange }: Props = $props();

  const id = $props.id();

  let { presetEquipment, presetTrimBallast } = $derived(aircraft);
  let equipment = $derived(aircraft.equipment.map(({ item }) => item));
  let trimBallast = $derived(aircraft.trimBallast.map(({ ballast }) => ballast));
  let mass = $derived(massQuantity(units.mass));
  let arm = $derived(centerOfGravityQuantity(units.centerOfGravity));

  /** The sheet still shows this item while it closes, so it does not follow the changes of the list. */
  let edited = $state.raw<Edited>();
  let open = $state(false);
  let restoreFailed = $state<AircraftChange['type']>();

  /** Returns the names of all items except the one at the index. */
  function otherNames(items: { name: string }[], index: number): string[] {
    return items.filter((_, other) => other !== index).map(({ name }) => name);
  }

  function editEquipment(index: number): void {
    let item = equipment[index];
    edited = { type: 'equipment', index, item, otherNames: otherNames(equipment, index) };
    open = true;
  }

  function editTrimBallast(index: number): void {
    let ballast = trimBallast[index];
    edited = { type: 'trimBallast', index, ballast, otherNames: otherNames(trimBallast, index) };
    open = true;
  }

  /** Replaces or adds the item at an index. Without an item, it removes the item at the index. */
  function replaced<T>(items: T[], index: number, item?: T): T[] {
    return [...items.slice(0, index), ...(item ? [item] : []), ...items.slice(index + 1)];
  }

  async function store(change: AircraftChange): Promise<void> {
    await onChange(change);
    open = false;
  }

  function storeEquipment(index: number, item?: Equipment): Promise<void> {
    return store({ type: 'equipment', equipment: replaced(equipment, index, item) });
  }

  function storeTrimBallast(index: number, ballast?: TrimBallast): Promise<void> {
    return store({ type: 'trimBallast', trimBallast: replaced(trimBallast, index, ballast) });
  }

  async function restore(change: AircraftChange): Promise<void> {
    restoreFailed = undefined;
    try {
      await onChange(change);
    } catch {
      restoreFailed = change.type;
    }
  }

  function text(value: number, quantity: Quantity): string {
    return `${formatDisplayQuantity(value, quantity)}\u00a0${quantity.unit}`;
  }

  function armText(armMeters: number | null): { detail?: string } {
    return armMeters === null ? {} : { detail: m.arm_value({ arm: text(armMeters, arm) }) };
  }
</script>

{#snippet heading(
  headingId: string,
  title: string,
  items: { name: string }[],
  presetItems: { name: string }[],
  restoreChange: AircraftChange,
)}
  <div class="heading">
    <h2 id={headingId}>{title}</h2>
    {#if presetItems.length > 0 && JSON.stringify(items) !== JSON.stringify(presetItems)}
      <IconButton
        icon="i-mdi-undo-variant"
        label={m.restore_preset_value({ value: presetItems.map(({ name }) => name).join(', ') })}
        onclick={() => void restore(restoreChange)}
      />
    {/if}
  </div>
  {#if restoreFailed === restoreChange.type}
    <p class="error" role="alert">{m.change_failed()}</p>
  {/if}
{/snippet}

<ScreenScaffold
  {backHref}
  {backLabel}
  title={m.equipment_and_ballast_heading()}
  subtitle={aircraftRegistration(aircraft)}
>
  <div class="sections">
    <p class="hint">{m.equipment_hint()}</p>
    <section aria-labelledby="{id}-equipment">
      {@render heading(`${id}-equipment`, m.equipment_heading(), equipment, presetEquipment, {
        type: 'equipment',
        equipment: null,
      })}
      <Card>
        {#each equipment as item, index (item.name)}
          <ValueRow
            label={item.name}
            {...armText(item.armMeters)}
            value={text(item.mass, mass)}
            onclick={() => editEquipment(index)}
          />
        {:else}
          <p class="empty">{m.equipment_empty()}</p>
        {/each}
      </Card>
      <Button size="large" variant="secondary" onclick={() => editEquipment(equipment.length)}>
        <span aria-hidden="true" class="i-mdi-plus"></span>
        {m.add_equipment()}
      </Button>
    </section>
    <section aria-labelledby="{id}-trim-ballast">
      {@render heading(
        `${id}-trim-ballast`,
        m.trim_ballast_heading(),
        trimBallast,
        presetTrimBallast,
        { type: 'trimBallast', trimBallast: null },
      )}
      <Card>
        {#each aircraft.trimBallast as { ballast, maxPieces }, index (ballast.name)}
          <ValueRow
            label={ballast.name}
            {...armText(ballast.armMeters)}
            value="{maxPieces} × {text(ballast.pieceMass, mass)}"
            onclick={() => editTrimBallast(index)}
          />
        {:else}
          <p class="empty">{m.trim_ballast_empty()}</p>
        {/each}
      </Card>
      <Button size="large" variant="secondary" onclick={() => editTrimBallast(trimBallast.length)}>
        <span aria-hidden="true" class="i-mdi-plus"></span>
        {m.add_trim_ballast()}
      </Button>
    </section>
  </div>
</ScreenScaffold>

{#if edited?.type === 'trimBallast'}
  {let { index, ballast, otherNames } = $derived(edited)}
  <SheetDialog
    {open}
    title={ballast?.name ?? m.add_trim_ballast()}
    layout="adaptive"
    onClose={() => (open = false)}
  >
    <TrimBallastForm
      {ballast}
      {otherNames}
      {units}
      onSave={(newBallast) => storeTrimBallast(index, newBallast)}
      {...ballast && { onRemove: () => storeTrimBallast(index) }}
    />
  </SheetDialog>
{:else if edited}
  {let { index, item, otherNames } = $derived(edited)}
  <SheetDialog
    {open}
    title={item?.name ?? m.add_equipment()}
    layout="adaptive"
    onClose={() => (open = false)}
  >
    <EquipmentForm
      {item}
      {otherNames}
      {units}
      onSave={(newItem) => storeEquipment(index, newItem)}
      {...item && { onRemove: () => storeEquipment(index) }}
    />
  </SheetDialog>
{/if}

<style>
  .sections,
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
  }

  .sections {
    gap: var(--space-5);
  }

  .heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: var(--target-min);
    margin: 0 var(--space-1);
  }

  section > :global(button) {
    margin-block-start: var(--space-3);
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
