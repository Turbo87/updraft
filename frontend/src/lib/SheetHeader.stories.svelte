<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';
  import { action } from 'storybook/actions';

  import SheetHeader from './SheetHeader.svelte';

  const { Story } = defineMeta({
    title: 'Components/SheetHeader',
    component: SheetHeader,
    parameters: {
      docs: {
        description: {
          component:
            'Use this row as the header of a `MapSheet`. It shows the content between an optional back button and the close button, which returns to the map. Pass the `compact` value of the sheet, so that the row becomes lower while the list is scrolled.',
        },
      },
    },
    args: { compact: false, onClose: action('onClose') },
  });
</script>

<Story name="Default" args={{ children }} />
<Story
  name="With back button"
  args={{ children, back: { label: 'Back', onclick: action('back') } }}
/>
<Story name="Compact" args={{ children, compact: true }} />

{#snippet children()}<h1>Düsseldorf CTR</h1>{/snippet}

<style>
  h1 {
    flex: 1;
    margin: 0;
    font: var(--text-row-label);
  }
</style>
