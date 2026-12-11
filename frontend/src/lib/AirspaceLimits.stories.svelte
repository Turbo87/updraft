<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import AirspaceLimits from './AirspaceLimits.svelte';

  const { Story } = defineMeta({
    title: 'Components/AirspaceLimits',
    component: AirspaceLimits,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use airspace limits to show the vertical extent of an airspace in a small space. The upper limit is on top of a line, and the lower limit is below it. Numeric limits use the selected altitude unit. Heights above ground end with AGL. Heights above mean sea level have no suffix, as on aeronautical charts. Flight levels, ground, and unlimited limits use their short forms. Screen readers announce each value with its limit name.',
        },
      },
    },
    args: { altitudeUnit: 'ft' },
  });
</script>

<Story
  name="Feet and ground"
  args={{
    upper: { referenceDatum: 1, unit: 1, value: 5000 },
    lower: { referenceDatum: 0, unit: 0, value: 0 },
  }}
/>
<Story
  name="Flight level and AGL"
  args={{
    upper: { referenceDatum: 2, unit: 6, value: 95 },
    lower: { referenceDatum: 0, unit: 1, value: 1500 },
  }}
/>
<Story
  name="Unlimited, in meters"
  args={{
    upper: { unlimited: true },
    lower: { referenceDatum: 1, unit: 1, value: 4500 },
    altitudeUnit: 'm',
  }}
/>
<Story
  name="Large"
  args={{
    upper: { referenceDatum: 0, unit: 1, value: 5000 },
    lower: { referenceDatum: 1, unit: 1, value: 2500 },
    large: true,
  }}
/>
