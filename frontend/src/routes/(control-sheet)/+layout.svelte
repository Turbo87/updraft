<!--
@component
Controls the map while a control sheet is open. A control sheet is a `MapSheet`
with a few controls for the flight, such as the QNH.

The map follows the ownship as without a sheet, and the ownship stays in the
middle of the area that the sheet does not cover. The map takes no input, and a
tap outside the sheet closes it. The second tap of a double tap that opened the
sheet does not close it.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';

  import { untrack } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet } from '#lib/control-sheet-history.js';
  import { mapPadding, setPaddingInPlace } from '#lib/map-padding.js';
  import { TapLock } from '#lib/tap-lock.js';
  import { setControlSheet } from './control-sheet';

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const { mapState } = getAppContext();
  const NO_PADDING = { top: 0, right: 0, bottom: 0, left: 0 };

  let covered = $state.raw({ bottom: 0, left: 0 });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    let padding = mapPadding(map, covered);
    untrack(() => {
      // The map follows the center of the padded area, so the padding moves the ownship there.
      if (mapState.followMode) map.easeTo({ padding });
      else setPaddingInPlace(map, padding);
    });
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    return () => {
      if (!mapState.followMode) {
        setPaddingInPlace(map, NO_PADDING);
        return;
      }
      map.easeTo({ padding: NO_PADDING });
      // A drag can stop the animation and would leave a part of the padding.
      // With reduced motion, the camera has already moved, and the next
      // `moveend` can belong to another sheet.
      if (map.isMoving()) map.once('moveend', () => setPaddingInPlace(map, NO_PADDING));
    };
  });

  const tapLock = new TapLock();
  tapLock.lock();

  function closeFromOutside(event: MouseEvent) {
    if (!tapLock.ignores(event)) void closeControlSheet();
  }

  setControlSheet({ setCoveredArea: (area) => (covered = area) });
</script>

<!-- The sheet has its own close button for the keyboard and for screen readers. -->
<button class="outside" type="button" tabindex="-1" aria-hidden="true" onclick={closeFromOutside}
></button>
{@render children()}

<style>
  .outside {
    position: absolute;
    inset: 0;
    border: 0;
    background: transparent;
    pointer-events: auto;
    /* A pinch must not zoom the page. */
    touch-action: none;
    -webkit-tap-highlight-color: transparent;
  }
</style>
