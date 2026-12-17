<!--
@component
The card at the start of each page of the flight setup. It shows the takeoff mass, and a
tap lists its parts and shows the center of gravity. Without an empty mass, it asks for this
mass instead.
-->

<script lang="ts">
  import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from './open-aircraft-value.js';

  import Button from '#lib/Button.svelte';
  import { centerOfGravityWarning } from '#lib/center-of-gravity/center-of-gravity.js';
  import CenterOfGravityResult from '#lib/center-of-gravity/CenterOfGravityResult.svelte';
  import { partColor, partLabel } from '#lib/mass-parts.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity, wingLoadingQuantity } from '#lib/quantity.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import MassBar from './MassBar.svelte';

  type Props = {
    /** `null` if neither the pilot nor the preset supplies the empty mass. */
    takeoffMass: TakeoffMass | null;
    /** The wing loading in kg/m², or `null` without a wing area. */
    wingLoading: number | null;
    units: UnitSettings;
    /** Opens the page with a missing value of the aircraft. */
    onEnterValue: (value: AircraftValue) => void;
  };

  let { takeoffMass, wingLoading, units, onEnterValue }: Props = $props();

  let open = $state(false);
  let mass = $derived(massQuantity(units.mass));
  let wingLoadingText = $derived.by(() => {
    if (wingLoading === null) return null;
    let quantity = wingLoadingQuantity(units.wingLoading);
    return `${formatDisplayQuantity(wingLoading, quantity)}\u00a0${quantity.unit}`;
  });

  let warning = $derived.by(() => {
    if (!takeoffMass) return undefined;
    let { centerOfGravity, totalKilograms, max } = takeoffMass;
    // The bar already says that the mass is above the maximum takeoff mass.
    let status = centerOfGravity.type === 'known' ? centerOfGravity.current.status : null;
    if (status === 'massTooHigh' && max !== null && totalKilograms > max) return undefined;
    return centerOfGravityWarning(centerOfGravity);
  });
  let masses = $derived<[number | null, number | null]>([
    takeoffMass?.items.find(({ part }) => part.type === 'emptyAircraft')?.kilograms ?? null,
    takeoffMass?.max ?? null,
  ]);

  function enterEmptyMass(): void {
    onEnterValue({ type: 'emptyAircraft' });
  }
</script>

<ResponsiveCard>
  {#if takeoffMass}
    <button type="button" aria-haspopup="dialog" onclick={() => (open = true)}>
      <span class="sr-only">{m.takeoff_mass_heading()}</span>
      <MassBar {takeoffMass} unit={units.mass} />
      {#if warning}
        <span class="warning">
          <span aria-hidden="true" class="i-mdi-alert"></span>
          <span>{warning}</span>
        </span>
      {/if}
      <span class="more">
        <span>
          {#if wingLoadingText}{m.wing_loading_value({ wingLoading: wingLoadingText })}{/if}
        </span>
        <span class="details">
          {m.details_label()}<span aria-hidden="true" class="i-mdi-chevron-right"></span>
        </span>
      </span>
    </button>
  {:else}
    <div class="unknown">
      <h2>{m.takeoff_mass_unknown()}</h2>
      <p>{m.takeoff_mass_unknown_hint()}</p>
      <Button size="large" onclick={enterEmptyMass}>{m.enter_empty_mass()}</Button>
    </div>
  {/if}
</ResponsiveCard>

<SheetDialog
  open={open && takeoffMass !== null}
  title={m.takeoff_mass_heading()}
  layout="adaptive"
  onClose={() => (open = false)}
>
  {#if takeoffMass}
    <MassBar {takeoffMass} unit={units.mass} />
    <ul>
      {#each takeoffMass.items as { part, kilograms } (part)}
        <li>
          <span aria-hidden="true" class="color" style:background={partColor(part)}></span>
          <span class="label">
            {partLabel(part)}
            {#if part.type === 'emptyAircraft' && takeoffMass.emptyMassFromPreset}
              <small>{m.mass_typical()}</small>
            {/if}
          </span>
          <strong>{formatDisplayQuantity(kilograms, mass)}&nbsp;{mass.unit}</strong>
        </li>
      {/each}
    </ul>
    {#if takeoffMass.emptyMassFromPreset}
      <div class="enter">
        <Button size="large" variant="secondary" onclick={enterEmptyMass}>
          {m.enter_own_empty_mass()}
        </Button>
      </div>
    {/if}
    <section>
      <h3>{m.center_of_gravity_label()}</h3>
      <CenterOfGravityResult
        centerOfGravity={takeoffMass.centerOfGravity}
        {masses}
        {units}
        onEnter={onEnterValue}
      />
    </section>
  {/if}
</SheetDialog>

<style>
  button {
    display: grid;
    gap: var(--space-2);
    width: 100%;
    padding: var(--space-4) calc(var(--space-5) + var(--card-safe-area-end)) var(--space-3)
      calc(var(--space-5) + var(--card-safe-area-start));
    border: 0;
    background: none;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .warning {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    gap: var(--space-1);
    padding: 0.125rem 0.5rem;
    border-radius: var(--radius-control);
    background: var(--color-danger-surface);
    color: var(--color-danger-text);
    font: 700 1.125rem / 1.2 var(--font-ui);
  }

  .warning > [aria-hidden] {
    flex: 0 0 auto;
  }

  .more {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .details {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    color: var(--color-link);
  }

  .details span {
    font-size: 1.375rem;
  }

  .unknown {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-4) calc(var(--space-5) + var(--card-safe-area-end)) var(--space-5)
      calc(var(--space-5) + var(--card-safe-area-start));
  }

  h2 {
    margin: 0;
    font: 700 1.25rem / 1.3 var(--font-ui);
  }

  p {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  ul {
    margin: var(--space-3) 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-block: var(--space-2);
    font: var(--text-row-label);
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  .color {
    flex: 0 0 auto;
    width: 1rem;
    height: 1rem;
    border-radius: 0.25rem;
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  section {
    margin-block-start: var(--space-5);
  }

  h3 {
    margin: 0 0 var(--space-3);
    font: 700 1.25rem / 1.3 var(--font-ui);
  }

  .enter {
    display: grid;
    margin-block-start: var(--space-4);
  }

  strong {
    font: 700 1.25rem / 1.2 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }
</style>
