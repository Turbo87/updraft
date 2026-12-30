<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { SheetSize } from './sheet-sizes.js';

  import { tick, untrack } from 'svelte';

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
    /**
     * The height of a bottom sheet. A drag, the mouse wheel, and the grabber change it.
     *
     * Without a size, the sheet is as high as its content, up to the height of
     * `full`, and the user cannot resize it. The line below the header then
     * shows only when the content is too high for the sheet and scrolls.
     */
    size?: SheetSize;
    /** The header. It gets `compact` while the list is scrolled away from its top. */
    header: Snippet<[{ compact: boolean }]>;
    /**
     * The list. In a bottom sheet with a size, it scrolls only at full size.
     * Below full size, a drag on the list resizes the sheet. A focused input
     * stays in view when the on-screen keyboard makes the sheet lower.
     */
    children: Snippet;
    /** The action bar at the bottom of the sheet. Without it, the sheet has no action bar. */
    actions?: Snippet;
    /**
     * Receives the screen area that the sheet covers, in CSS pixels from the
     * bottom and the left edge of the screen. A bottom sheet covers the bottom,
     * and a side panel covers the left. It gets a new value after each change
     * of the sheet height or the screen size.
     */
    onCoveredArea: (area: { bottom: number; left: number }) => void;
    /**
     * The scroll position of the list, in CSS pixels from its top. A new sheet
     * starts at this position, and a scroll changes it. A sheet whose list does
     * not scroll resets it to 0.
     */
    scrollTop?: number;
    /**
     * The height of the header area while the header is not compact, in CSS
     * pixels. The sheet sets it while the header is not compact. A new sheet
     * that starts with a compact header needs it to restore a `scrollTop` near
     * the end of the list.
     */
    expandedHeaderHeight?: number;
  };

  let {
    label,
    size = $bindable(),
    header,
    children,
    actions,
    onCoveredArea,
    scrollTop = $bindable(0),
    expandedHeaderHeight = $bindable(0),
  }: Props = $props();

  let screenWidth = $state(0);
  let screenHeight = $state(0);
  let sheetWidth = $state(0);
  let sheetHeight = $state(0);
  let sheet = $state<HTMLElement>();
  /** The largest height of the sheet. */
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

  /**
   * The screen height in CSS pixels below which a sheet without a size is a side
   * panel in landscape. It is the 36rem limit of the `adaptive` layout of
   * `SheetDialog`.
   */
  const LOW_SCREEN_HEIGHT = 576;

  /**
   * Shows a side panel on the left instead of a bottom sheet.
   *
   * A sheet with a size has long content and uses the full height of each
   * landscape screen. A sheet without a size needs less height, so it is a
   * panel only on a low screen.
   */
  const panel = $derived(
    screenWidth > screenHeight && (size !== undefined || screenHeight < LOW_SCREEN_HEIGHT),
  );
  const scrollable = $derived(panel || size === undefined || size === 'full');

  $effect(() => {
    // Before the first measurement, `panel` is unknown.
    if (!list || screenHeight === 0) return;
    if (!scrollable) scrollTop = 0;
    let element = list;
    // The list scrolls only after the DOM has the new sheet height.
    void tick().then(() => (element.scrollTop = scrollTop));
  });

  $effect(() => {
    if (screenHeight === 0) return;
    void [sheetWidth, sheetHeight];
    let height = size && heights[size];
    let side = panel;
    let current = true;
    // The sheet moves to its place only after the DOM update that follows the
    // first measurement, so `sheetWidth` and `sheetHeight` can be too old here.
    void tick().then(() => {
      if (!current || !sheet) return;
      if (side) onCoveredArea({ bottom: 0, left: sheet.offsetLeft + sheet.offsetWidth });
      else onCoveredArea({ bottom: height ?? sheet.offsetHeight, left: 0 });
    });
    return () => (current = false);
  });

  /** Tells whether the sheet shows the layout that follows from the first measurement. */
  let placed = $state(false);
  $effect(() => {
    if (!sheet || screenHeight === 0) return;
    let element = sheet;
    void tick().then(() => {
      // Applies the new layout while the transitions are still off.
      void element.offsetHeight;
      placed = true;
    });
  });

  /** The sheet height before its last change, in CSS pixels. */
  let previousHeight = 0;
  $effect(() => {
    let isLower = sheetHeight < previousHeight;
    previousHeight = sheetHeight;
    if (!isLower || !untrack(() => scrollable && dragHeight === null)) return;
    // The on-screen keyboard makes the sheet lower, step by step in a transition. The list then hides a focused
    // field near its end, and the browser does not scroll to it.
    list?.querySelector('input:focus')?.scrollIntoView({ block: 'nearest' });
    // The effect that restores the scroll position can run after this one, and before the scroll event.
    saveScrollTop();
  });

  function saveScrollTop() {
    // The browser can report the last scroll after the sheet closed. `list` is then not set.
    if (list) scrollTop = list.scrollTop;
  }

  /**
   * Returns the element that scrolls the list, or `undefined` while the sheet is not in the DOM. A
   * script can scroll it at each size, also when the user cannot. In that case, call
   * `keepScrollPosition()` or scroll back to 0 at the end.
   */
  export function scroller(): HTMLElement | undefined {
    return list;
  }

  /**
   * Lets the user scroll on from a position that a script set with `scroller()`. A bottom sheet
   * below full size grows to full size if its list is not at the top.
   */
  export function keepScrollPosition(): void {
    if (scrollable || !list || list.scrollTop === 0) return;
    scrollTop = list.scrollTop;
    size = 'full';
  }

  /** The list scroll distance in CSS pixels that makes the header compact. */
  const SCROLLED_THRESHOLD = 8;
  const compact = $derived(scrollTop > SCROLLED_THRESHOLD && scrollable);
  $effect(() => {
    if (!compact) expandedHeaderHeight = topHeight;
  });
  /** The height that the list area has while the header is not compact. */
  const expandedListHeight = $derived(topHeight + listHeight - expandedHeaderHeight);
  const endSpaceHeight = $derived(
    `max(100% - ${expandedListHeight}px, ${expandedHeaderHeight - topHeight}px)`,
  );

  /** The vertical distance in CSS pixels before a touch or mouse movement becomes a drag. */
  const DRAG_THRESHOLD = 8;

  type Drag = { start: SheetSize; startY: number; active: boolean };
  let drag: Drag | null = null;
  let suppressClick = false;

  function begin(y: number) {
    if (panel || !size) return;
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
      if (panel || !size) return;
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
  <div class={['limit', { panel: panel && !size }]} bind:clientHeight={limitHeight}></div>
  <section
    class={[
      'sheet',
      { dragging: dragHeight !== null, panel, 'content-height': !size, compact, placed },
    ]}
    aria-label={label}
    style:height={screenHeight > 0 && !panel && size ? `${dragHeight ?? heights[size]}px` : null}
    bind:this={sheet}
    bind:offsetWidth={sheetWidth}
    bind:offsetHeight={sheetHeight}
    {@attach gestures}
  >
    <div
      class={[
        'top',
        { 'without-grabber': panel || !size, 'without-line': !size && sheetHeight < limitHeight },
      ]}
      bind:clientHeight={topHeight}
    >
      {#if size && !panel}
        <button
          class="grabber"
          type="button"
          aria-label={m.sheet_resize()}
          onclick={() => {
            if (size) size = nextSheetSize(size);
          }}
        >
          <span></span>
        </button>
      {/if}
      {@render header({ compact })}
    </div>
    <div
      class={['list', { scrollable }]}
      bind:clientHeight={listHeight}
      bind:this={list}
      onscroll={saveScrollTop}
    >
      {@render children()}
      {#if compact}
        <div class="end-space" style:height={endSpaceHeight}></div>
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
    /* Keeps a strip of the map visible below the top safe area. */
    --full-height: calc(100% - var(--safe-area-top) - 24px);
    --panel-height: calc(
      100% - 2 * var(--space-2) - var(--safe-area-top) - var(--safe-area-bottom)
    );
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  /* Measures the largest height of the sheet. */
  .limit {
    position: absolute;
    height: var(--full-height);
  }

  .limit.panel {
    height: var(--panel-height);
  }

  .sheet {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    width: min(100%, 34rem);
    margin-inline: auto;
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

  /* The change from the unmeasured layout must not animate, also in the header content. */
  .sheet:not(.placed),
  .sheet:not(.placed) :global(*) {
    transition: none;
  }

  .sheet.content-height {
    --max-height: var(--full-height);
    max-height: var(--max-height);
  }

  /*
   * Only a sheet at its largest height scrolls. It keeps this height when the
   * compact header makes the content low enough for a smaller sheet.
   */
  .sheet.content-height.compact {
    height: var(--max-height);
  }

  .sheet.panel {
    top: calc(var(--space-2) + var(--safe-area-top));
    right: auto;
    bottom: calc(var(--space-2) + var(--safe-area-bottom));
    left: calc(var(--space-2) + var(--safe-area-left));
    /* `--panel-width` makes the panel narrower for short content. */
    width: min(var(--panel-width, 380px), 46%);
    margin: 0;
    border-radius: var(--radius-sheet);
    box-shadow: var(--shadow-overlay);
  }

  .sheet.panel.content-height {
    top: auto;
    --max-height: var(--panel-height);
  }

  .top,
  .actions {
    flex: 0 0 auto;
  }

  /*
   * The padding is the space above a header without a grabber. A sheet with a
   * grabber has it too. Otherwise, the padding would animate when a rotation of
   * the screen changes a bottom sheet to a side panel.
   */
  .top {
    padding-top: var(--space-2);
    border-bottom: 1px solid var(--color-separator);
    transition: padding-top var(--duration-base) var(--ease-standard);
  }

  /* Keeps the space of the line, so that the header does not move. */
  .without-line {
    border-bottom-color: transparent;
  }

  .compact .without-grabber {
    padding-top: 0;
  }

  .grabber {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 32px;
    /* Covers the space above the header. */
    margin-top: calc(-1 * var(--space-2));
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

  /* A field that scrolls into view also shows its border. */
  .list :global(input) {
    scroll-margin-block: var(--space-2);
  }

  /*
   * Follows the content and is as high as the part that the compact header lost,
   * so the scroll range stays the same. Otherwise, a list with a small overflow
   * would fit completely and scroll back to its top, and the header would grow
   * again. A height from a measurement would come one frame too late.
   *
   * A new sheet restores its scroll position before it measures its list area.
   * There, only the measured header heights give the height in time.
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
  .panel .actions {
    padding-bottom: var(--space-2);
  }

  .panel .safe-area {
    height: 0;
  }
</style>
