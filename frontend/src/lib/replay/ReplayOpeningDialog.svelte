<!--
@component
Shows the progress while the app reads a replay file, and the error when it cannot use the file.
-->

<script lang="ts">
  import type { ReplayOpening } from '#lib/stores/replay.svelte.js';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetDialog from '#lib/SheetDialog.svelte';

  type Props = {
    /** `null` hides the dialog. */
    opening: ReplayOpening | null;
    /** Cancels the opening, or closes the error. */
    onCancel: () => void;
    onChooseAnother: () => void;
  };

  let { opening, onCancel, onChooseAnother }: Props = $props();

  const ERRORS = {
    unusable: m.replay_open_failed,
    severalSections: m.replay_open_several_sections,
    noData: m.replay_open_no_data,
  };

  const error = $derived(opening?.error && ERRORS[opening.error]());
</script>

<!-- The second tap of a double tap on a Replay button can hit the scrim. It must not cancel the
  opening. -->
<SheetDialog
  open={opening !== null}
  title={error ? m.replay_open_failed_title() : m.replay_opening()}
  icon={error ? 'i-mdi-alert-circle-outline' : 'i-updraft-replay'}
  closeOnScrim={Boolean(error)}
  onClose={onCancel}
>
  <div class="body">
    {#if opening?.fileName}<p class="file">{opening.fileName}</p>{/if}
    {#if error}
      <p role="alert">{error}</p>
      <div class="actions">
        <Button size="large" style="width: 100%" onclick={onChooseAnother}>
          {m.replay_choose_another()}
        </Button>
        <Button size="large" variant="secondary" style="width: 100%" onclick={onCancel}>
          {m.close()}
        </Button>
      </div>
    {:else}
      <!-- The app does not know the duration, so the bar has no value. -->
      <div class="track" role="progressbar" aria-label={m.replay_opening()}>
        <div class="bar"></div>
      </div>
      <Button size="large" variant="secondary" style="width: 100%" onclick={onCancel}>
        {m.cancel()}
      </Button>
    {/if}
  </div>
</SheetDialog>

<style>
  .body {
    display: grid;
    gap: var(--space-4);
  }

  p {
    margin: 0;
    font: var(--text-body);
  }

  .file {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    overflow-wrap: anywhere;
  }

  .track {
    height: var(--space-2);
    overflow: hidden;
    border-radius: var(--space-1);
    background: var(--color-control-surface-pressed);
  }

  .bar {
    width: 40%;
    height: 100%;
    border-radius: inherit;
    background: var(--color-action-primary-surface);
    animation: slide 1.2s ease-in-out infinite alternate;
  }

  @keyframes slide {
    to {
      transform: translateX(150%);
    }
  }

  .actions {
    display: grid;
    gap: var(--space-2);
  }

  @media (prefers-reduced-motion: reduce) {
    .bar {
      width: 100%;
      animation: none;
    }
  }
</style>
