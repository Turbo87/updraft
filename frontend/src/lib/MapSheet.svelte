<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { SheetSize } from './sheet-sizes.js';

  import { tick } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';
  import {
    adjacentSheetSize,
    nextSheetSize,
    settledSheetSize,
    sheetHeights,
  } from './sheet-sizes.js';

  type Props = {
    /** The accessible name of the sheet. */
    label: string;
    /** The height in portrait. A drag, the mouse wheel, and the grabber change it. */
    size: SheetSize;
    /** The header. It gets `compact` while the list is scrolled away from its top. */
    header: Snippet<[{ compact: boolean }]>;
    /**
     * The list. It scrolls only at full size. Below full size, a drag on the
     * list resizes the sheet.
     */
    children: Snippet;
    /** The action bar at the bottom of the sheet. Without it, the sheet has no action bar. */
    actions?: Snippet;
    /**
     * Receives the screen area that the sheet covers, in CSS pixels from the
     * bottom and the left edge of the screen. In portrait, the sheet covers
     * the bottom. In landscape, the panel covers the left. It gets a new value
     * after each change of the size or the screen size.
     */
    onCoveredArea: (area: { bottom: number; left: number }) => void;
    /**
     * The scroll position of the list, in CSS pixels from its top. A new sheet
     * starts at this position, and a scroll changes it. A sheet whose list does
     * not scroll resets it to 0.
     */
    scrollTop?: number;
  };

  let {
    label,
    size = $bindable(),
    header,
    children,
    actions,
    onCoveredArea,
    scrollTop = $bindable(0),
  }: Props = $props();

  let screenWidth = $state(0);
  let screenHeight = $state(0);
  let sheetWidth = $state(0);
  let sheet = $state<HTMLElement>();
  let limitHeight = $state(0);
  let topHeight = $state(0);
  /** The height of the action bar, or of the bottom safe area without an action bar. */
  let actionsHeight = $state(0);
  const heights = $derived(
    sheetHeights({
      screen: screenHeight,
      limit: limitHeight,
      chrome: topHeight + actionsHeight,
    }),
  );

  /** The sheet height during a drag, in CSS pixels. */
  let dragHeight = $state<number | null>(null);
  let list = $state<HTMLElement>();
  let listHeight = $state(0);

  /** Shows a full-height side panel on the left instead of a bottom sheet. */
  const landscape = $derived(screenWidth > screenHeight);
  const scrollable = $derived(landscape || size === 'full');

  $effect(() => {
    // Before the first measurement, `landscape` is unknown.
    if (!list || screenHeight === 0) return;
    if (!scrollable) scrollTop = 0;
    let element = list;
    // The list scrolls only after the DOM has the new sheet height.
    void tick().then(() => (element.scrollTop = scrollTop));
  });

  $effect(() => {
    if (screenHeight === 0) return;
    if (landscape) onCoveredArea({ bottom: 0, left: (sheet?.offsetLeft ?? 0) + sheetWidth });
    else onCoveredArea({ bottom: heights[size], left: 0 });
  });

  /** The list scroll distance in CSS pixels that makes the header compact. */
  const SCROLLED_THRESHOLD = 8;
  const compact = $derived(scrollTop > SCROLLED_THRESHOLD && scrollable);
  /** The last height of the header area while it was not compact. */
  let expandedTopHeight = $state(0);
  $effect(() => {
    if (!compact) expandedTopHeight = topHeight;
  });
  /** The height that the list area has while the header is not compact. */
  const expandedListHeight = $derived(topHeight + listHeight - expandedTopHeight);

  /** The vertical distance in CSS pixels before a touch or mouse movement becomes a drag. */
  const DRAG_THRESHOLD = 8;

  type Drag = { start: SheetSize; startY: number; active: boolean };
  let drag: Drag | null = null;
  let suppressClick = false;

  function begin(y: number) {
    if (landscape) return;
    drag = { start: size, startY: y, active: false };
  }

  /** Resizes the sheet, or ends the drag so that the list scrolls. */
  function move(y: number, event: Event) {
    if (!drag) return;
    let grow = drag.startY - y;
    if (!drag.active) {
      if (Math.abs(grow) < DRAG_THRESHOLD) return;
      // At full size, the list scrolls up, and it scrolls down until it reaches its top.
      if (size === 'full' && (grow > 0 || (list?.scrollTop ?? 0) > 0)) {
        drag = null;
        return;
      }
      drag.active = true;
      drag.startY = y;
      grow = 0;
    }
    event.preventDefault();
    let height = heights[drag.start] + grow;
    dragHeight = Math.min(heights.full, Math.max(heights.peek, height));
  }

  function end() {
    if (drag?.active && dragHeight !== null) {
      size = settledSheetSize(heights, drag.start, dragHeight);
      // The release of a mouse drag also fires a click on the element below the pointer.
      suppressClick = true;
      setTimeout(() => (suppressClick = false));
    }
    dragHeight = null;
    drag = null;
  }

  /**
   * Handles drags and the mouse wheel on the whole sheet.
   *
   * Touch input uses touch events, because only a `touchmove` listener can
   * stop the native list scroll after the gesture has started. Mouse input
   * uses pointer events, and the window gets the moves outside the sheet.
   */
  function gestures(sheet: HTMLElement) {
    let touchStart = (event: TouchEvent) => begin(event.touches[0].clientY);
    let touchMove = (event: TouchEvent) => move(event.touches[0].clientY, event);
    let pointerDown = (event: PointerEvent) => {
      if (event.pointerType === 'mouse' && event.button === 0) begin(event.clientY);
    };
    let pointerMove = (event: PointerEvent) => {
      if (event.pointerType === 'mouse') move(event.clientY, event);
    };
    let pointerUp = (event: PointerEvent) => {
      if (event.pointerType === 'mouse') end();
    };
    let click = (event: MouseEvent) => {
      if (!suppressClick) return;
      event.preventDefault();
      event.stopPropagation();
    };
    // The wheel changes the size before the list scrolls, as a drag does.
    let wheel = (event: WheelEvent) => {
      if (landscape) return;
      if (size !== 'full' && event.deltaY > 0) {
        event.preventDefault();
        size = adjacentSheetSize(size, 1);
      } else if (size === 'full' && event.deltaY < 0 && (list?.scrollTop ?? 0) <= 0) {
        event.preventDefault();
        size = adjacentSheetSize(size, -1);
      }
    };
    // The native drag of a link or an image would cancel a mouse drag that starts on it.
    let dragStart = (event: DragEvent) => event.preventDefault();

    sheet.addEventListener('touchstart', touchStart, { passive: true });
    sheet.addEventListener('touchmove', touchMove, { passive: false });
    sheet.addEventListener('touchend', end);
    sheet.addEventListener('touchcancel', end);
    sheet.addEventListener('pointerdown', pointerDown);
    window.addEventListener('pointermove', pointerMove);
    window.addEventListener('pointerup', pointerUp);
    sheet.addEventListener('click', click, true);
    sheet.addEventListener('wheel', wheel, { passive: false });
    sheet.addEventListener('dragstart', dragStart);
    return () => {
      sheet.removeEventListener('touchstart', touchStart);
      sheet.removeEventListener('touchmove', touchMove);
      sheet.removeEventListener('touchend', end);
      sheet.removeEventListener('touchcancel', end);
      sheet.removeEventListener('pointerdown', pointerDown);
      window.removeEventListener('pointermove', pointerMove);
      window.removeEventListener('pointerup', pointerUp);
      sheet.removeEventListener('click', click, true);
      sheet.removeEventListener('wheel', wheel);
      sheet.removeEventListener('dragstart', dragStart);
    };
  }
</script>

<div class="screen" bind:clientWidth={screenWidth} bind:clientHeight={screenHeight}>
  <div class="limit" bind:clientHeight={limitHeight}></div>
  <section
    class="sheet"
    class:dragging={dragHeight !== null}
    class:landscape
    aria-label={label}
    style:height={screenHeight > 0 && !landscape ? `${dragHeight ?? heights[size]}px` : null}
    bind:this={sheet}
    bind:offsetWidth={sheetWidth}
    {@attach gestures}
  >
    <div class="top" bind:clientHeight={topHeight}>
      {#if !landscape}
        <button
          class="grabber"
          type="button"
          aria-label={m.sheet_resize()}
          onclick={() => (size = nextSheetSize(size))}
        >
          <span></span>
        </button>
      {/if}
      {@render header({ compact })}
    </div>
    <div
      class="list"
      class:scrollable
      bind:clientHeight={listHeight}
      bind:this={list}
      onscroll={() => (scrollTop = list?.scrollTop ?? 0)}
    >
      {@render children()}
      {#if compact}
        <div class="end-space" style:height={`calc(100% - ${expandedListHeight}px)`}></div>
      {/if}
    </div>
    {#if actions}
      <div class="actions" bind:clientHeight={actionsHeight}>
        {@render actions()}
      </div>
    {:else}
      <div class="safe-area" bind:clientHeight={actionsHeight}></div>
    {/if}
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
    border-radius: var(--radius-sheet) var(--radius-sheet) 0 0;
    background: var(--color-card-surface);
    box-shadow: var(--shadow-sheet);
    color: var(--color-text);
    pointer-events: auto;
    transition: height var(--duration-base) var(--ease-standard);
    /* A drag on the sheet must not select text. */
    user-select: none;
    -webkit-user-select: none;
  }

  .sheet.dragging {
    transition: none;
  }

  .sheet.landscape {
    top: calc(var(--space-2) + var(--safe-area-top));
    right: auto;
    bottom: calc(var(--space-2) + var(--safe-area-bottom));
    left: calc(var(--space-2) + var(--safe-area-left));
    width: min(380px, 46%);
    border-radius: var(--radius-sheet);
    box-shadow: var(--shadow-overlay);
  }

  .top,
  .actions {
    flex: 0 0 auto;
  }

  .top {
    border-bottom: 1px solid var(--color-separator);
  }

  /* The panel has no grabber above the header. */
  .landscape .top {
    padding-top: var(--space-2);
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
    position: relative;
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
  }

  .list.scrollable {
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  /*
   * Follows the content and is as high as the part that the compact header lost,
   * so the scroll range stays the same. Otherwise, a list with a small overflow
   * would fit completely and scroll back to its top, and the header would grow
   * again. A height from a measurement would come one frame too late.
   */
  .end-space {
    position: absolute;
    width: 1px;
  }

  .actions {
    padding: var(--space-2) var(--space-4) calc(var(--space-2) + var(--safe-area-bottom));
    border-top: 1px solid var(--color-separator);
  }

  .safe-area {
    flex: 0 0 auto;
    height: var(--safe-area-bottom);
  }

  /* The panel already keeps clear of the bottom safe area. */
  .landscape .actions {
    padding-bottom: var(--space-2);
  }

  .landscape .safe-area {
    height: 0;
  }
</style>
