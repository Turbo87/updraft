<script module lang="ts">
  import type { SheetSize } from './sheet-sizes.js';

  import preview from '../../.storybook/preview';
  import MapSheet from './MapSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/MapSheet',
    component: MapSheet,
    parameters: {
      docs: {
        description: {
          component:
            'Use this sheet to show details or controls over a map, such as the map inspector. It does not block the page: the map outside the sheet stays usable, and the sheet has no close action of its own. Use `SheetHeader` as its header, which has a close button. `onCoveredArea` reports the screen area that the sheet covers, so that the page can keep the map content visible. Use `SheetDialog` for details that block the page until the user closes them.\n\nSet `size` for a long list that the user scans while looking at the map. In portrait, the sheet is at the bottom center, at most 34rem wide, and has three fixed heights that do not depend on the content: peek shows only the header and the actions, half covers 55 percent of the screen, and full stops 24 pixels below the top safe area. A drag anywhere on the sheet, the list included, resizes the sheet first. The list scrolls only at full height, and a downward drag at the top of the list makes the sheet smaller. The mouse wheel changes the height in the same way. A tap on the grabber changes to the next height. On a screen that is wider than it is high, the sheet is a full-height side panel on the left, and the list always scrolls.\n\nOmit `size` for short content, such as a few controls. The sheet is then as high as its content, up to the full height, and the user cannot resize it. The line below the header shows only when the content scrolls. The sheet is at the bottom center of the screen and at most 34rem wide. On a screen that is wider than it is high and lower than 36rem, it is a side panel on the left. `--panel-width` sets the width of the panel, which is 380 pixels by default.',
        },
      },
    },
  });
</script>

{#snippet sheet(size: SheetSize | undefined, rows = 20, screen = 'portrait')}
  <div class={['map-placeholder', screen]}>
    <MapSheet label="Nearby" {size} onCoveredArea={() => {}}>
      {#snippet header()}<p class="placeholder header">Header</p>{/snippet}
      {#each { length: rows }, row (row)}<p class="placeholder">Row {row + 1}</p>{/each}
      {#snippet actions()}<p class="placeholder">Actions</p>{/snippet}
    </MapSheet>
  </div>
{/snippet}

<Story name="Peek" asChild>{@render sheet('peek')}</Story>
<Story name="Half" asChild>{@render sheet('half')}</Story>
<Story name="Full" asChild>{@render sheet('full')}</Story>
<Story name="Tablet in portrait" asChild>{@render sheet('half', 20, 'tablet-portrait')}</Story>
<Story name="Landscape" asChild>{@render sheet('half', 20, 'phone-landscape')}</Story>
<Story name="Content height" asChild>{@render sheet(undefined, 4)}</Story>
<Story name="Content height, phone in landscape" asChild>
  {@render sheet(undefined, 4, 'phone-landscape')}
</Story>
<Story name="Content height, tablet in landscape" asChild>
  {@render sheet(undefined, 4, 'tablet-landscape')}
</Story>

<style>
  .map-placeholder {
    position: relative;
    height: 40rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }

  .portrait {
    max-width: 30rem;
  }

  .tablet-portrait {
    width: 48rem;
    height: 64rem;
  }

  .phone-landscape {
    width: 48rem;
    height: 24rem;
  }

  .tablet-landscape {
    width: 64rem;
  }

  .placeholder {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    font: var(--text-body);
  }

  .header {
    font-weight: 600;
  }
</style>
