<script module lang="ts">
  import type { MultiPolygon, Polygon } from 'geojson';
  import type { ComponentProps } from 'svelte';

  import { defineMeta } from '@storybook/sveltekit';

  import AirspaceOutline from './AirspaceOutline.svelte';

  const notched: Polygon = {
    type: 'Polygon',
    coordinates: [
      [
        [6.0, 50.7],
        [6.3, 50.7],
        [6.3, 50.95],
        [6.18, 50.95],
        [6.18, 50.85],
        [6.1, 50.85],
        [6.1, 50.95],
        [6.0, 50.95],
        [6.0, 50.7],
      ],
    ],
  };
  const parts: MultiPolygon = {
    type: 'MultiPolygon',
    coordinates: [
      [
        [
          [6.0, 50.7],
          [6.1, 50.7],
          [6.05, 50.8],
          [6.0, 50.7],
        ],
      ],
      [
        [
          [6.2, 50.75],
          [6.35, 50.75],
          [6.35, 50.9],
          [6.2, 50.9],
          [6.2, 50.75],
        ],
      ],
    ],
  };

  const { Story } = defineMeta({
    title: 'Components/AirspaceOutline',
    component: AirspaceOutline,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use an airspace outline to show the shape of an airspace and the position of a selected point in it. The outline has the color of the airspace type on the map. The fill has the color of the band that the map draws inside the airspace. An airspace without a band on the map has no fill. The shape has north up and fits into a square. Holes are not drawn. A geometry without a polygon draws nothing. The icon is hidden from assistive technology because the surrounding text names the airspace. It is one em square by default. Set `--airspace-outline-size` on the component or a parent to change the size.',
        },
      },
    },
    args: { type: 4, icaoClass: 3 },
  });

  type Args = ComponentProps<typeof AirspaceOutline>;
</script>

{#snippet template(args: Args)}
  <div class="specimen"><AirspaceOutline {...args} /></div>
{/snippet}

<Story
  name="Control zone"
  args={{ geometry: notched, position: { latitudeDegrees: 50.78, longitudeDegrees: 6.2 } }}
  {template}
/>
<Story
  name="Restricted area"
  args={{ geometry: notched, type: 1, position: { latitudeDegrees: 50.9, longitudeDegrees: 6.05 } }}
  {template}
/>
<Story
  name="Information region"
  args={{
    geometry: notched,
    type: 10,
    icaoClass: 8,
    position: { latitudeDegrees: 50.78, longitudeDegrees: 6.2 },
  }}
  {template}
/>
<Story
  name="Several parts"
  args={{ geometry: parts, type: 21, position: { latitudeDegrees: 50.8, longitudeDegrees: 6.3 } }}
  {template}
/>

<style>
  .specimen {
    --airspace-outline-size: 4rem;
  }
</style>
