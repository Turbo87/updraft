<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayNumber } from './quantity';
  import ResponsiveCard from './ResponsiveCard.svelte';
  import { convertDistance } from './units';

  /** The slider positions in the selected unit. After 0, they follow a logarithmic scale. */
  const STEPS = [
    0, 1, 2, 3, 5, 7, 10, 15, 20, 30, 50, 70, 100, 150, 200, 300, 500, 700, 1000,
  ] as const;

  type Props = {
    distance: RelativeAltitudeDistance;
    unit: DistanceUnit;
    setDistance: (distance: RelativeAltitudeDistance) => Promise<void>;
  };

  const id = $props.id();

  let { distance, unit, setDistance }: Props = $props();

  /** The position that the pilot selected, until the core accepts or rejects it. */
  let selected = $state<number | null>(null);
  let failed = $state(false);
  let saved = $derived(convertDistance(distance, unit));
  let position = $derived(selected ?? nearestPosition(saved));
  let value = $derived(selected === null ? saved : STEPS[selected]!);
  let text = $derived(`${formatDisplayNumber(value, { min: 0, max: 1 })} ${unit}`);

  function nearestPosition(value: number): number {
    let differences = STEPS.map((step) => Math.abs(step - value));
    return differences.indexOf(Math.min(...differences));
  }

  async function save(position: number) {
    selected = position;
    failed = false;
    try {
      await setDistance(STEPS[position]! / convertDistance(1, unit));
    } catch {
      failed = true;
    } finally {
      // The pilot can move the slider again before the command completes.
      if (selected === position) selected = null;
    }
  }
</script>

<div>
  <label for={id}>{m.relative_altitude_distance_label()}</label>
  <ResponsiveCard error={failed}>
    <div class="control">
      <output for={id}>{text}</output>
      <input
        {id}
        type="range"
        min="0"
        max={STEPS.length - 1}
        value={position}
        aria-valuetext={text}
        aria-describedby={`${id}-description`}
        oninput={(event) => (selected = event.currentTarget.valueAsNumber)}
        onchange={(event) => save(event.currentTarget.valueAsNumber)}
      />
      <p id={`${id}-description`}>{m.relative_altitude_distance_description()}</p>
    </div>
  </ResponsiveCard>
  {#if failed}
    <p class="error" role="alert">{m.relative_altitude_distance_change_failed()}</p>
  {/if}
</div>

<style>
  label {
    display: block;
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .control {
    padding-block: var(--space-3);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
  }

  output {
    display: block;
    color: var(--color-value-text);
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
  }

  input {
    display: block;
    width: 100%;
    height: var(--target-min);
    margin: 0;
    accent-color: var(--color-focus-ring);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
    font-weight: 500;
  }

  .error {
    margin: var(--space-2) var(--space-1) 0;
    color: var(--color-error-text);
  }
</style>
