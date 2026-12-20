<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import MassesScreen from './MassesScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;

  const { Story } = preview.meta({
    title: 'Screens/Aircraft masses',
    component: MassesScreen,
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
<Story
  name="Not in the preset"
  args={{
    configuration: {
      ...configuration,
      emptyMass: null,
      emptyMassFromPreset: false,
      presetEmptyMass: null,
    },
  }}
/>
<Story
  name="Own values"
  args={{
    configuration: {
      ...configuration,
      emptyMass: 262.5,
      emptyMassFromPreset: false,
      emptyArmMeters: 0.6125,
      maxTakeoffMass: 500,
    },
  }}
/>
<Story
  name="Empty mass too high"
  args={{ configuration: { ...configuration, emptyMass: 540, emptyMassFromPreset: false } }}
/>
