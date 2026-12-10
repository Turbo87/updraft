<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { SheetSize } from './sheet-sizes.js';

  import { m } from '#lib/paraglide/messages.js';
  import { nextSheetSize, sheetHeights } from './sheet-sizes.js';

  type Props = {
    /** The accessible name of the sheet. */
    label: string;
    size: SheetSize;
    header: Snippet;
    /** The list. It scrolls only at full size. */
    children: Snippet;
    /** The action bar at the bottom of the sheet. */
    actions: Snippet;
    /**
     * Receives the height of the screen area that the sheet covers, in CSS
     * pixels from the bottom edge of the screen. It gets a new value after
     * each change of the size or the screen height.
     */
    onCameraInset: (inset: { bottom: number }) => void;
  };

  let { label, size = $bindable(), header, children, actions, onCameraInset }: Props = $props();

  let screenHeight = $state(0);
  let limitHeight = $state(0);
  let topHeight = $state(0);
  let actionsHeight = $state(0);
  const heights = $derived(
    sheetHeights({ screen: screenHeight, limit: limitHeight, chrome: topHeight + actionsHeight }),
  );

  $effect(() => {
    if (screenHeight > 0) onCameraInset({ bottom: heights[size] });
  });
</script>

<div class="screen" bind:clientHeight={screenHeight}>
  <div class="limit" bind:clientHeight={limitHeight}></div>
  <section
    class="sheet"
    aria-label={label}
    style:height={screenHeight > 0 ? `${heights[size]}px` : null}
  >
    <div class="top" bind:clientHeight={topHeight}>
      <button
        class="grabber"
        type="button"
        aria-label={m.inspector_resize()}
        onclick={() => (size = nextSheetSize(size))}
      >
        <span></span>
      </button>
      {@render header()}
    </div>
    <div class="list" class:scrollable={size === 'full'}>
      {@render children()}
    </div>
    <div class="actions" bind:clientHeight={actionsHeight}>
      {@render actions()}
    </div>
  </section>
</div>

<style>
  .screen {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  /* Sets the full height. It keeps a strip of the map visible below the top safe area. */
  .limit {
    position: absolute;
    top: calc(var(--safe-area-top) + 24px);
    bottom: 0;
  }

  .sheet {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 16px 16px 0 0;
    background: var(--color-card-surface);
    box-shadow: 0 -4px 24px rgb(0 0 0 / 22%);
    color: var(--color-text);
    pointer-events: auto;
    transition: height var(--duration-base) var(--ease-standard);
  }

  .top,
  .actions {
    flex: 0 0 auto;
  }

  .top {
    border-bottom: 1px solid var(--color-separator);
  }

  .grabber {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 32px;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: pointer;
  }

  .grabber span {
    width: 40px;
    height: 5px;
    border-radius: 3px;
    background: var(--color-border-strong);
  }

  .list {
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
  }

  .list.scrollable {
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .actions {
    padding: var(--space-2) var(--space-4) calc(var(--space-2) + var(--safe-area-bottom));
    border-top: 1px solid var(--color-separator);
  }
</style>
