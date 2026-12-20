<script module lang="ts">
  import { fleetFixture, JS3_FLAPS, NO_FLAPS } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import FlapsScreen from './FlapsScreen.svelte';

  const base = fleetFixture().aircraft[0]!.configurations[0]!;
  const configuration = { ...base, flaps: JS3_FLAPS, presetFlaps: JS3_FLAPS };

  /** Returns a setting with speeds in km/h. */
  function setting(name: string, bestFrom: number | null, max: number | null) {
    return {
      name,
      bestFromMetersPerSecond: bestFrom && bestFrom / 3.6,
      maxMetersPerSecond: max && max / 3.6,
    };
  }

  const ownFlaps = {
    referenceMassKilograms: null,
    settings: [
      setting('S1', 215, 285),
      setting('S', 172, null),
      setting('-2', 145, 295),
      setting('-1', null, 280),
      setting('0', 102, 200),
      setting('+1', null, null),
      setting('+2', 102, 200),
      setting('Landing', null, 160),
    ],
  };
  const maxSpeedsOnly = JS3_FLAPS.settings.map((setting) => ({
    ...setting,
    bestFromMetersPerSecond: null,
  }));

  const { Story } = preview.meta({
    title: 'Screens/Aircraft flaps',
    component: FlapsScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration,
      subtitle: 'D-KJSC, 18 m',
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the configuration',
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story name="Own settings" args={{ configuration: { ...configuration, flaps: ownFlaps } }} />
<Story
  name="Maximum speeds only"
  args={{
    configuration: {
      ...configuration,
      flaps: { referenceMassKilograms: null, settings: maxSpeedsOnly },
    },
  }}
/>
<Story name="Knots" args={{ units: { ...metricUnits, speed: 'kt', mass: 'lb' } }} />
<Story name="No flaps" args={{ configuration: base }} />
<Story name="Not set" args={{ configuration: { ...base, flaps: null, presetFlaps: null } }} />
<Story name="Removed" args={{ configuration: { ...configuration, flaps: NO_FLAPS } }} />
