<!--
@component
Marks an aircraft as a buddy with a color. The row has the four colors that the pilot most likely
wants, and a button that opens a dialog with all colors. A tap on the selected color removes the
mark.

The order of the row changes only after a choice in the dialog, because a color that moves under the
finger would cause a wrong tap.
-->

<script lang="ts">
  import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
  import type { RadioId } from '#lib/protocol/generated/RadioId.js';
  import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';

  import { untrack } from 'svelte';

  import { BUDDY_COLOR_NAMES, BUDDY_COLORS } from '#lib/buddy-colors.js';
  import { m } from '#lib/paraglide/messages.js';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import { quickColors } from './quick-colors';

  type Props = {
    radioId: RadioId;
    /** The name of the aircraft for the text of the dialog. */
    name: string;
    /** The records of all aircraft, for the colors that the pilot uses most. */
    records: TrafficRecords;
    /** Saves the color, or removes the mark with `null`. */
    onChange: (color: BuddyColor | null) => Promise<void>;
  };

  let { radioId, name, records, onChange }: Props = $props();

  const id = $props.id();
  const selected = $derived(records[radioId]?.buddyColor ?? null);
  let colors = $state.raw(
    untrack(() =>
      quickColors(records, radioId, selected ?? records[radioId]?.lastBuddyColor ?? null),
    ),
  );
  let choosing = $state(false);
  let failed = $state(false);

  /** Returns whether the change succeeded. */
  async function change(color: BuddyColor | null): Promise<boolean> {
    failed = false;
    try {
      await onChange(color);
      return true;
    } catch {
      failed = true;
      return false;
    }
  }

  async function choose(color: BuddyColor): Promise<void> {
    choosing = false;
    if (await change(color)) colors = quickColors(records, radioId, color);
  }

  function remove(): void {
    choosing = false;
    void change(null);
  }
</script>

<div class="row">
  <span id={`${id}-label`}>{m.buddy_label()}</span>
  <div class="colors" role="group" aria-labelledby={`${id}-label`}>
    {#each colors as color (color)}
      <button
        type="button"
        aria-label={m.buddy_color_value({ color })}
        aria-pressed={color === selected}
        onclick={() => change(color === selected ? null : color)}
      >
        {@render swatch(color)}
      </button>
    {/each}
    <button type="button" aria-label={m.buddy_all_colors()} onclick={() => (choosing = true)}>
      <span class="swatch more">
        <span class="i-mdi-dots-horizontal" aria-hidden="true"></span>
      </span>
    </button>
  </div>
</div>
{#if failed}
  <p role="alert">{m.change_failed()}</p>
{/if}

<SheetDialog
  open={choosing}
  title={m.buddy_color_heading()}
  description={m.buddy_color_description({ name })}
  layout="adaptive"
  onClose={() => (choosing = false)}
>
  <div class="all" role="group" aria-label={m.buddy_all_colors()}>
    {#each BUDDY_COLOR_NAMES as color (color)}
      <button type="button" aria-pressed={color === selected} onclick={() => choose(color)}>
        {@render swatch(color)}
        {m.buddy_color_value({ color })}
      </button>
    {/each}
  </div>
  {#if selected}
    <button class="remove" type="button" onclick={remove}>{m.buddy_remove()}</button>
  {/if}
</SheetDialog>

{#snippet swatch(color: BuddyColor)}
  <span class="swatch" style:background={BUDDY_COLORS[color]}>
    {#if color === selected}<span class="i-mdi-star" aria-hidden="true"></span>{/if}
  </span>
{/snippet}

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font: 600 1.0625rem / 1.3 var(--font-ui);
  }

  .colors {
    display: flex;
    flex: 0 1 240px;
    min-width: 0;
  }

  button {
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-text);
    cursor: pointer;
  }

  /* The row must also fit with a large font, so the size of its targets does not depend on the font.
     The narrow panel of a small phone in landscape has less than 48 pixels for each target. */
  .colors button {
    flex: 1 1 0;
    min-width: 0;
    height: 48px;
  }

  button:focus-visible {
    border-radius: var(--radius-control);
    outline-offset: -2px;
  }

  .swatch {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border: 1px solid var(--color-slate-900);
    border-radius: 50%;
    color: var(--color-slate-900);
    font-size: 1.125rem;
  }

  .more {
    border: 0;
    background: var(--color-action-secondary-surface);
    color: var(--color-action-secondary-text);
    font-size: 1.25rem;
  }

  [aria-pressed='true'] .swatch {
    box-shadow:
      0 0 0 3px var(--color-card-surface),
      0 0 0 5px var(--color-text);
  }

  p {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .all {
    display: grid;
    /* Five columns, or fewer with large text, so that the longest name fits. */
    grid-template-columns: repeat(
      auto-fit,
      minmax(max(3.25rem, (100% - 4 * var(--space-1)) / 5), 1fr)
    );
    gap: var(--space-1);
  }

  .all button {
    gap: var(--space-2);
    padding-block: var(--space-3) var(--space-2);
    font: 500 0.9375rem / 1.2 var(--font-ui);
  }

  .all .swatch {
    width: 2.5rem;
    height: 2.5rem;
    font-size: 1.5rem;
  }

  .remove {
    width: 100%;
    height: var(--target-min);
    margin-top: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-action-secondary-surface);
    color: var(--color-action-secondary-text);
    font: var(--text-button);
  }
</style>
