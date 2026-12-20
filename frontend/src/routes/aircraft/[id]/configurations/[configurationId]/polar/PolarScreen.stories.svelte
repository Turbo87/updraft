<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { LS8_18M_POLAR, previewPolarFixture } from '#lib/polar.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import PolarScreen from './PolarScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;

  const { Story } = preview.meta({
    title: 'Screens/Aircraft polar',
    component: PolarScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration,
      subtitle: 'D-0008, 15 m',
      units: metricUnits,
      backLabel: 'Back to the configuration',
      onLeave: () => {},
      previewPolar: async (polar) => previewPolarFixture(polar),
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story
  name="Own values"
  args={{ configuration: { ...configuration, polar: LS8_18M_POLAR, wingArea: 10.9 } }}
/>
<Story
  name="Other units"
  args={{
    units: {
      ...metricUnits,
      speed: 'kt',
      verticalSpeed: 'ft/min',
      mass: 'lb',
      wingLoading: 'lb/ft²',
    },
  }}
/>
<Story
  name="Unknown preset"
  args={{
    configuration: {
      ...configuration,
      polar: null,
      presetPolar: null,
      wingArea: null,
      presetWingArea: null,
    },
  }}
/>
