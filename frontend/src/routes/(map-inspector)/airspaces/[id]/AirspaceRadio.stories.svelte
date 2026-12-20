<script module lang="ts">
  import type { AirspaceFrequency } from '#lib/airspace.js';

  import preview from '../../../../../.storybook/preview';
  import AirspaceRadio from './AirspaceRadio.svelte';

  const TOWER: AirspaceFrequency = { name: 'TOWER', primary: true, unit: 2, value: '118.805' };

  const { Story } = preview.meta({
    title: 'Airspace details/AirspaceRadio',
    component: AirspaceRadio,
    parameters: {
      docs: {
        description: {
          component:
            'The radio box shows the primary frequency and the primary squawk of an airspace in large type. The header of the frequency is the station name. A missing value shows a dash. The box lists at most two other frequencies in small type.',
        },
      },
    },
  });
</script>

<Story
  name="Frequency and squawk"
  args={{ frequencies: [TOWER], transponderSettings: [{ code: '7000', primary: true }] }}
/>
<Story name="Frequency only" args={{ frequencies: [TOWER] }} />
<Story name="No data" />
<Story
  name="Several frequencies"
  args={{
    frequencies: [
      TOWER,
      { name: 'ATIS', unit: 2, value: '130.655' },
      { unit: 2, value: '121.500' },
      { name: 'RADAR', unit: 2, value: '125.875' },
    ],
  }}
/>
<Story
  name="Long station name"
  args={{ frequencies: [{ ...TOWER, name: 'SCHLEISSHEIM INFORMATION/RADIO' }] }}
/>
