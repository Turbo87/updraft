<!--
@component
The mass of a trim ballast with a button on each side that adds or removes one piece.
-->

<script lang="ts">
  import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
  import type { PublishedTrimBallast } from '#lib/protocol/generated/PublishedTrimBallast.js';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import StepperRow from '#lib/StepperRow.svelte';

  type Props = {
    trimBallast: PublishedTrimBallast;
    unit: MassUnit;
    /** Rejects if the change failed. */
    onChange: (pieces: number) => Promise<void>;
  };

  let { trimBallast, unit, onChange }: Props = $props();

  let { ballast, maxPieces } = $derived(trimBallast);
  const pieces = new SelectedValue(
    () => trimBallast.pieces,
    (pieces) => onChange(pieces),
  );

  function massText(pieces: number): string {
    let mass = formatDisplayQuantity(pieces * ballast.pieceMass, massQuantity(unit));
    return `${mass}\u00a0${unit}`;
  }
</script>

<StepperRow
  label={ballast.name}
  detail={m.trim_ballast_pieces({ pieces: pieces.shown, maxPieces })}
  step={massText(1)}
  atMin={pieces.shown <= 0}
  atMax={pieces.shown >= maxPieces}
  failed={pieces.failed}
  onDecrease={() => void pieces.select(pieces.shown - 1)}
  onIncrease={() => void pieces.select(pieces.shown + 1)}
>
  <output>{massText(pieces.shown)}</output>
</StepperRow>

<style>
  output {
    align-self: center;
    min-width: 5rem;
    font: 700 1.25rem / 1.2 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
</style>
