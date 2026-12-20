<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import WaterBallastScreen from './WaterBallastScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;
  const ownTanks = [
    { name: 'Wing', capacityLiters: 156, dump: { timeSeconds: 300 }, armMeters: 0.247 },
    { name: 'Tips', capacityLiters: 22, dump: { timeSeconds: null }, armMeters: 0.48 },
    { name: 'Tail', capacityLiters: 5.8, dump: { timeSeconds: 270 }, armMeters: 4.285 },
    { name: 'Trim', capacityLiters: 8.9, dump: null, armMeters: 4.51 },
  ];

  const { Story } = preview.meta({
    title: 'Screens/Aircraft water ballast',
    component: WaterBallastScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration,
      subtitle: 'D-0008, 15 m',
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the configuration',
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story name="Own tanks" args={{ configuration: { ...configuration, waterTanks: ownTanks } }} />
<Story
  name="US gallons"
  args={{
    configuration: { ...configuration, waterTanks: ownTanks },
    units: { ...metricUnits, volume: 'US gal' },
  }}
/>
<Story name="No tanks" args={{ configuration: { ...configuration, waterTanks: [] } }} />
<Story
  name="Not known"
  args={{ configuration: { ...configuration, waterTanks: null, presetWaterTanks: null } }}
/>
