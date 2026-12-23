<!--
@component
The center of gravity of the active aircraft with its chart, or the names of the missing
values.
-->

<script lang="ts">
  import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
  import type { CenterOfGravityStatus } from '#lib/protocol/generated/CenterOfGravityStatus.js';
  import type { MassPart } from '#lib/protocol/generated/MassPart.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { partLabel } from '#lib/mass-parts.js';
  import { m } from '#lib/paraglide/messages.js';
  import { isOutside, pathStatusText, pointTexts, statusText } from './center-of-gravity.js';
  import CenterOfGravityChart from './CenterOfGravityChart.svelte';

  type Props = {
    centerOfGravity: CenterOfGravity;
    /** The empty mass and the maximum takeoff mass in kilograms. An unknown mass is `null`. */
    masses: [number | null, number | null];
    units: UnitSettings;
    /**
     * Opens the page with a missing value, which is the arm of a part or the limits. Without this
     * property, the missing values are only a text.
     */
    onEnter?: (missing: MassPart | 'limits') => void;
  };

  let { centerOfGravity, masses, units, onEnter }: Props = $props();

  type Missing = { value: MassPart | 'limits'; label: string; detail: string };

  let missing = $derived.by<Missing[]>(() => {
    if (centerOfGravity.type !== 'missing') return [];
    let arms = centerOfGravity.arms.map((part) => ({
      value: part,
      label: partLabel(part),
      detail: m.center_of_gravity_missing_arm(),
    }));
    if (!centerOfGravity.limits) return arms;
    let limits = { label: m.center_of_gravity_limits(), detail: m.mass_unknown() };
    return [{ value: 'limits', ...limits }, ...arms];
  });
</script>

{#snippet row(label: string, detail: string)}
  <span class="label">{label}</span>
  <span class="detail">{detail}</span>
{/snippet}

{#snippet status(status: CenterOfGravityStatus, text: string)}
  <span class={['status', isOutside(status) ? 'outside' : status]}>
    <span aria-hidden="true" class={status === 'within' ? 'i-mdi-check-circle' : 'i-mdi-alert'}
    ></span>
    {text}
  </span>
{/snippet}

<div class="result">
  {#if centerOfGravity.type === 'missing'}
    <div class="summary">
      <span aria-hidden="true" class="i-mdi-information-outline"></span>
      <div>
        <strong>{m.center_of_gravity_missing()}</strong>
        <p>{m.center_of_gravity_missing_hint()}</p>
      </div>
    </div>
    <ul>
      {#each missing as { value, label, detail } (label)}
        <li>
          {#if onEnter}
            <button type="button" onclick={() => onEnter(value)}>
              {@render row(label, detail)}
              <span aria-hidden="true" class="i-mdi-chevron-right"></span>
            </button>
          {:else}
            <div class="row">{@render row(label, detail)}</div>
          {/if}
        </li>
      {/each}
    </ul>
  {:else}
    {let { current, dump, limits } = $derived(centerOfGravity)}
    <ul class="points">
      <li>
        <span aria-hidden="true" class={['key', { outside: isOutside(current.status) }]}></span>
        <div>
          <strong>{m.center_of_gravity_now(pointTexts(current, units.centerOfGravity))}</strong>
          {@render status(current.status, statusText(current.status))}
        </div>
      </li>
      {#if dump}
        <li>
          <span aria-hidden="true" class={['key', 'dump', { outside: isOutside(dump.end.status) }]}
          ></span>
          <div>
            <strong>
              {m.center_of_gravity_after_dump(pointTexts(dump.end, units.centerOfGravity))}
            </strong>
            {@render status(dump.end.status, statusText(dump.end.status))}
            {#if dump.pathStatus}
              {@render status(dump.pathStatus, pathStatusText(dump.pathStatus))}
            {/if}
          </div>
        </li>
      {/if}
    </ul>
    <CenterOfGravityChart {limits} {masses} {current} {dump} {units} />
    <p>{m.center_of_gravity_information()}</p>
  {/if}
</div>

<style>
  .result {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  .summary {
    display: flex;
    gap: var(--space-3);
  }

  .summary > span {
    flex: 0 0 auto;
    font-size: 1.5rem;
  }

  .summary > div {
    min-width: 0;
  }

  .status {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    font: var(--text-row-detail);
    font-weight: 600;
  }

  .status > span {
    flex: 0 0 auto;
  }

  .status.within {
    color: light-dark(var(--color-emerald-700), var(--color-emerald-300));
  }

  .status.caution {
    color: var(--color-caution-text);
  }

  .status.outside {
    color: var(--color-error-text);
  }

  strong {
    font: var(--text-row-label);
    font-weight: 700;
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font: var(--text-row-label);
  }

  ul:not(.points) li {
    border-block-start: 1px solid var(--color-separator);
    overflow-wrap: anywhere;
  }

  button,
  .row {
    display: flex;
    width: 100%;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--target-min);
  }

  .label {
    flex: 1;
    min-width: 0;
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  button {
    padding: var(--space-2) 0;
    border: 0;
    background: none;
    color: var(--color-text);
    font: inherit;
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

  button .i-mdi-chevron-right {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.375rem;
  }

  .points {
    display: grid;
    gap: var(--space-2);
  }

  .points li {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
  }

  .points div {
    min-width: 0;
  }

  .key {
    box-sizing: border-box;
    flex: 0 0 auto;
    width: 0.75rem;
    height: 0.75rem;
    border-radius: 50%;
    background: var(--color-text);
  }

  .key.dump {
    border: 3px solid light-dark(var(--color-sky-600), var(--color-sky-400));
    background: none;
  }

  .key.outside {
    border-color: light-dark(var(--color-red-700), var(--color-red-400));
  }

  .key.outside:not(.dump) {
    background: light-dark(var(--color-red-700), var(--color-red-400));
  }
</style>
