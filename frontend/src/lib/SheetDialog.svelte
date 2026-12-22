<script lang="ts">
  import type { Snippet } from 'svelte';

  import { Dialog } from 'bits-ui';

  import { closeOnBack } from './close-on-back.svelte.js';
  import IconButton from './IconButton.svelte';
  import { m } from './paraglide/messages.js';

  type SheetDialogProps = {
    /** Shows the dialog. The parent controls it, and `onClose` only requests a close. */
    open: boolean;
    /** The heading and the accessible name of the dialog. */
    title: string;
    /** Renders the title with a format, for example with subscripts. */
    formatTitle?: Snippet<[string]>;
    /** A line below the title. It is also the accessible description of the dialog. */
    description?: string;
    /** An icon class, such as `i-mdi-file`, that shows before the title. */
    icon?: string;
    /**
     * `dialog` always shows a centered dialog. `adaptive` shows a bottom sheet
     * when the window is narrower than 48rem or lower than 36rem, and a
     * centered dialog otherwise.
     */
    layout?: 'dialog' | 'adaptive';
    /** Whether a tap on the scrim requests a close. The default is `true`. */
    closeOnScrim?: boolean;
    children: Snippet;
    /**
     * Requests a close after the close button, Escape, the system Back, or a tap on the scrim with
     * `closeOnScrim`. The dialog stays open until the parent sets `open` to `false`.
     */
    onClose: () => void;
    /**
     * Runs when focus is about to move back after the dialog closes. Call
     * `event.preventDefault()` to move the focus yourself.
     */
    onCloseAutoFocus?: (event: Event) => void;
  };

  let {
    open,
    title,
    formatTitle,
    description,
    icon,
    layout = 'dialog',
    closeOnScrim = true,
    children,
    onClose,
    onCloseAutoFocus,
  }: SheetDialogProps = $props();

  closeOnBack(
    () => open,
    () => onClose(),
  );
</script>

<Dialog.Root
  bind:open={
    () => open,
    (next) => {
      if (!next) onClose();
    }
  }
>
  <Dialog.Portal>
    <Dialog.Overlay class="sheet-dialog-overlay" />
    <Dialog.Content
      class={['sheet-dialog-content', layout]}
      interactOutsideBehavior={closeOnScrim ? 'close' : 'ignore'}
      {onCloseAutoFocus}
    >
      <div class="header">
        {#if icon}
          <span aria-hidden="true" class={[icon, 'icon']}></span>
        {/if}
        <div class="heading">
          <Dialog.Title class="sheet-dialog-title" level={2}>
            {#if formatTitle}{@render formatTitle(title)}{:else}{title}{/if}
          </Dialog.Title>
          {#if description}
            <Dialog.Description class="sheet-dialog-description">
              {description}
            </Dialog.Description>
          {/if}
        </div>
        <Dialog.Close>
          {#snippet child({ props })}
            <IconButton
              {...props}
              class="sheet-dialog-close"
              icon="i-mdi-close"
              label={m.close()}
              variant="plain"
            />
          {/snippet}
        </Dialog.Close>
      </div>
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  /* `ConfirmDialog` uses 100 and 101, so that a confirmation shows above this dialog. */
  :global(.sheet-dialog-overlay) {
    position: fixed;
    z-index: 90;
    inset: 0;
    background: var(--color-scrim);
  }

  :global(.sheet-dialog-content) {
    position: fixed;
    z-index: 91;
    top: 50%;
    left: 50%;
    box-sizing: border-box;
    width: min(calc(100% - 2 * var(--space-6)), 34rem);
    max-height: calc(100% - 2 * var(--space-6));
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: var(--space-6);
    border-radius: var(--radius-dialog);
    background: var(--color-card-surface);
    box-shadow: var(--shadow-modal);
    color: var(--color-text);
    transform: translate(-50%, -50%);
  }

  @media not all and (min-width: 48rem) and (min-height: 36rem) {
    :global(.sheet-dialog-content.adaptive) {
      top: auto;
      right: 0;
      bottom: 0;
      left: 0;
      width: min(100%, 34rem);
      max-height: calc(100% - var(--safe-area-top) - var(--space-4));
      margin-inline: auto;
      padding-block: var(--space-4) calc(var(--space-5) + var(--safe-area-bottom));
      /* The space between the sheet and each side of the screen. The sheet does not cover it. */
      --side-gap: max(0px, (100% - 34rem) / 2);
      padding-inline: calc(var(--space-5) + max(0px, var(--safe-area-left) - var(--side-gap)))
        calc(var(--space-5) + max(0px, var(--safe-area-right) - var(--side-gap)));
      border-radius: var(--radius-sheet) var(--radius-sheet) 0 0;
      transform: none;
    }
  }

  .header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    margin-block-end: var(--space-4);
  }

  .icon {
    flex: 0 0 auto;
    /* Centers the icon on the first line of the title, which is 1.2 times the icon size. */
    margin-block-start: calc(var(--space-1) + 0.15rem);
    color: var(--color-text-muted);
    font-size: 1.5rem;
  }

  .heading {
    min-width: 0;
    flex: 1 1 auto;
    padding-block-start: var(--space-1);
  }

  :global(.sheet-dialog-title) {
    margin: 0;
    font: var(--text-screen-title);
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  :global(.sheet-dialog-description) {
    margin: 0;
    color: var(--color-text-muted);
  }

  /* The button keeps its full touch target, but its icon aligns with the content edge. */
  .header :global(.sheet-dialog-close) {
    margin: calc(-1 * var(--space-2)) calc(-1 * var(--space-2)) 0 0;
  }
</style>
