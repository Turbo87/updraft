<script module lang="ts">
  import type { SheetSize } from './sheet-sizes.js';

  import { defineMeta } from '@storybook/sveltekit';

  import InspectorSheet from './InspectorSheet.svelte';

  const { Story } = defineMeta({
    title: 'Map inspector/InspectorSheet',
    component: InspectorSheet,
    parameters: {
      docs: {
        description: {
          component:
            'The inspector sheet shows map inspection results over the live map. It does not block the map outside the sheet. It has three fixed heights that do not depend on the content: peek shows only the header and the actions, half covers 55 percent of the screen, and full stops 24 pixels below the top safe area. On a screen that is wider than it is high, the sheet is a full-height side panel on the left, and the list always scrolls. A drag anywhere on the sheet, the list included, resizes the sheet first. The list scrolls only at full height, and a downward drag at the top of the list makes the sheet smaller. The mouse wheel changes the height in the same way. A tap on the grabber changes to the next height.',
        },
      },
    },
  });
</script>

{#snippet sheet(size: SheetSize, landscape = false)}
  <div class="map-placeholder" class:landscape>
    <InspectorSheet label="Nearby" {size} onCameraInset={() => {}}>
      {#snippet header()}<p class="placeholder header">Header</p>{/snippet}
      {#each { length: 20 }, row (row)}<p class="placeholder">Row {row + 1}</p>{/each}
      {#snippet actions()}<p class="placeholder">Actions</p>{/snippet}
    </InspectorSheet>
  </div>
{/snippet}

<Story name="Peek" asChild>{@render sheet('peek')}</Story>
<Story name="Half" asChild>{@render sheet('half')}</Story>
<Story name="Full" asChild>{@render sheet('full')}</Story>
<Story name="Landscape" asChild>{@render sheet('half', true)}</Story>

<style>
  .map-placeholder {
    position: relative;
    height: 40rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }

  .map-placeholder.landscape {
    width: 48rem;
    height: 24rem;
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
