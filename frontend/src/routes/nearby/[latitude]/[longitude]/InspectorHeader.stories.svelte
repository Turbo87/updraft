<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import InspectorHeader from './InspectorHeader.svelte';

  const { Story } = defineMeta({
    title: 'Map inspector/InspectorHeader',
    component: InspectorHeader,
    parameters: {
      docs: {
        description: {
          component:
            'The inspector header shows the distance and the true bearing from the ownship to the selected position. The distance is large with a small uppercase label. The bearing is smaller, on the right. Without a GPS position, a notice replaces the values. The close button returns to the map. While the list is scrolled, the header is compact: one 48-pixel row without labels and with smaller values.',
        },
      },
    },
    args: { compact: false, onClose: () => {} },
  });
</script>

<Story
  name="With position"
  args={{ relation: { distance: { value: '12.4', unit: 'km' }, bearing: '271' } }}
/>
<Story name="Without position" args={{ relation: null }} />
<Story
  name="Compact"
  args={{ compact: true, relation: { distance: { value: '12.4', unit: 'km' }, bearing: '271' } }}
/>
