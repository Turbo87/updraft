<script module lang="ts">
  import type { Vne } from '#lib/protocol/generated/Vne.js';

  import { fleetFixture, LS8_SPEEDS, NO_SPEEDS } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { calculateVneTableFixture } from '#lib/vne.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import SpeedsScreen from './SpeedsScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;
  const ownTable: Vne = {
    speedMetersPerSecond: 270 / 3.6,
    constantUpToMeters: 4500,
    table: [
      { altitudeMeters: 6000, speedMetersPerSecond: 255 / 3.6 },
      { altitudeMeters: 7500, speedMetersPerSecond: 233 / 3.6 },
      { altitudeMeters: 9000, speedMetersPerSecond: 212 / 3.6 },
    ],
  };
  const ownSpeeds = {
    ...LS8_SPEEDS,
    stallSpeed: { speedMetersPerSecond: 72 / 3.6, massKilograms: 410 },
    va: 290 / 3.6,
    vne: ownTable,
  };

  const { Story } = preview.meta({
    title: 'Screens/Aircraft speeds',
    component: SpeedsScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration,
      subtitle: 'D-0008, 15 m',
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the configuration',
      calculateVneTable: async (vne, altitudes) => calculateVneTableFixture(vne, altitudes),
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story name="Own speeds" args={{ configuration: { ...configuration, speeds: ownSpeeds } }} />
<Story
  name="Knots and feet"
  args={{ units: { ...metricUnits, speed: 'kt', altitude: 'ft', mass: 'lb' } }}
/>
<Story
  name="Not set"
  args={{ configuration: { ...configuration, speeds: NO_SPEEDS, presetSpeeds: NO_SPEEDS } }}
/>
