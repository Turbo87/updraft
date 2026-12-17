<!--
@component
The center of gravity of the active aircraft with its chart, or the names of the missing
values.
-->

<script lang="ts">
  import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
  import type { CenterOfGravityRange } from '#lib/protocol/generated/CenterOfGravityRange.js';
  import type { MassPart } from '#lib/protocol/generated/MassPart.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { partLabel } from '#lib/mass-parts.js';
  import { m } from '#lib/paraglide/messages.js';
  import {
    cautionText,
    dumpProblemText,
    positionText,
    problemText,
    rangeText,
    roundedArm,
  } from './center-of-gravity.js';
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

  function limitsText(range: CenterOfGravityRange): string {
    let unit = units.centerOfGravity;
    let limits = m.center_of_gravity_limits_value({ range: rangeText(range, unit) });
    let caution = cautionText(range, unit);
    return caution ? `${limits}. ${caution}` : limits;
  }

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
    {@const { current, problem, inCautionZone, dump, limits } = centerOfGravity}
    {@const caution = !problem && inCautionZone}
    {@const unit = units.centerOfGravity}
    <div class={['summary', problem ? 'outside' : caution ? 'caution' : 'within']}>
      <span aria-hidden="true" class={problem || caution ? 'i-mdi-alert' : 'i-mdi-check-circle'}
      ></span>
      <div>
        <strong>
          {roundedArm(current.armMeters, unit)}&nbsp;{unit},
          {#if problem}
            {problemText(problem)}
          {:else if caution}
            {m.center_of_gravity_in_caution_zone()}
          {:else}
            {m.center_of_gravity_within()}
          {/if}
        </strong>
        <p>{limitsText(current.range)}</p>
      </div>
    </div>
    {#if dump?.problem && dump.problem !== problem}
      <div class="summary outside">
        <span aria-hidden="true" class="i-mdi-alert"></span>
        <div>
          <strong>{dumpProblemText(dump.problem)}</strong>
        </div>
      </div>
    {/if}
    <CenterOfGravityChart {limits} {masses} {current} {dump} outside={problem !== null} {units} />
    <ul class="legend">
      <li>
        <span aria-hidden="true" class={['key', { outside: problem !== null }]}></span>
        {m.center_of_gravity_now({ position: positionText(current) })}
      </li>
      {#if dump}
        <li>
          <span aria-hidden="true" class="key dump"></span>
          {m.center_of_gravity_after_dump({ position: positionText(dump.end) })}
        </li>
      {/if}
    </ul>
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

  .within > span {
    color: light-dark(var(--color-emerald-700), var(--color-emerald-300));
  }

  .caution > span,
  .caution strong {
    color: var(--color-caution-text);
  }

  .outside > span,
  .outside strong {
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

  ul:not(.legend) li {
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

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-5);
    font: var(--text-row-detail);
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .key {
    box-sizing: border-box;
    flex: 0 0 auto;
    width: 0.75rem;
    height: 0.75rem;
    border-radius: 50%;
    background: var(--color-text);
  }

  .key.outside {
    background: light-dark(var(--color-red-700), var(--color-red-400));
  }

  .key.dump {
    border: 3px solid light-dark(var(--color-sky-600), var(--color-sky-400));
    background: none;
  }
</style>
