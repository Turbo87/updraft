<script lang="ts">
  import { resolve } from '$app/paths';

  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';

  type Props = {
    ballast: number;
    setBallast: (value: number) => Promise<void>;
  };

  let { ballast, setBallast }: Props = $props();

  let ballastSaving = $state(false);
  let ballastError = $state<'invalid' | 'failed' | null>(null);

  async function changeBallast(event: Event & { currentTarget: HTMLInputElement }) {
    let input = event.currentTarget;
    let value = input.valueAsNumber;
    if (!Number.isFinite(value) || value < 0) {
      ballastError = 'invalid';
      return;
    }
    ballastSaving = true;
    ballastError = null;
    try {
      await setBallast(value);
    } catch {
      ballastError = 'failed';
    } finally {
      input.value = String(ballast);
      ballastSaving = false;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.flight_controls_heading()}
>
  <p>{m.flight_controls_reset_hint()}</p>
  <label class="ballast">
    <span>{m.ballast_label()} (L)</span>
    <input
      type="number"
      min="0"
      step="any"
      value={ballast}
      readonly={ballastSaving}
      aria-invalid={ballastError ? 'true' : undefined}
      onchange={changeBallast}
    />
  </label>
  <p>{m.ballast_hint()}</p>
  {#if ballastError}
    <p role="alert">
      {ballastError === 'invalid' ? m.ballast_invalid() : m.ballast_save_failed()}
    </p>
  {/if}
</ScreenScaffold>

<style>
  .ballast {
    margin-block-start: var(--space-6);
  }
  p {
    font: var(--text-caption);
    color: var(--color-text-muted);
  }
  label {
    display: grid;
    gap: var(--space-2);
  }
  label span {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--target-min);
    padding-inline: 0.875rem;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
    color: var(--color-text);
    font: var(--text-input);
  }
  input:focus-visible {
    outline: 2px solid var(--color-focus-ring);
  }
</style>
