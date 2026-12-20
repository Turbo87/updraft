<script module lang="ts">
  import { fleetFixture, JS3_LIMITS } from '#lib/aircraft.fixture.js';
  import { centerOfGravityFixture } from '#lib/center-of-gravity.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import CenterOfGravityScreen from './CenterOfGravityScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;
  const limits = configuration.centerOfGravityLimits!;
  const byMass = {
    ...configuration,
    maxTakeoffMass: 600,
    centerOfGravityLimits: JS3_LIMITS,
    presetCenterOfGravityLimits: JS3_LIMITS,
  };
  const { range } = limits.type === 'allMasses' ? limits : limits.limits[0]!;
  const aft = { kilograms: 337, armMeters: 0.412, range, status: 'tooFarAft' as const };

  const { Story } = preview.meta({
    title: 'Screens/Aircraft center of gravity',
    component: CenterOfGravityScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration: byMass,
      centerOfGravity: centerOfGravityFixture(),
      subtitle: 'D-0008, 15 m',
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the configuration',
      onChange: async () => {},
    },
  });
</script>

<Story name="Within the limits" />
<Story
  name="Too far forward during the water dump"
  args={{
    centerOfGravity: centerOfGravityFixture({
      endStatus: 'within',
      pathStatus: 'tooFarForward',
    }),
  }}
/>
<Story
  name="Caution zone"
  args={{
    centerOfGravity: centerOfGravityFixture({
      current: centerOfGravityFixture().dump!.end,
      dump: null,
    }),
  }}
/>
<Story
  name="Too far aft"
  args={{
    configuration,
    centerOfGravity: centerOfGravityFixture({
      current: aft,
      limits,
      dump: null,
    }),
  }}
/>
<Story
  name="Missing arms"
  args={{
    centerOfGravity: {
      type: 'missing',
      arms: [{ type: 'emptyAircraft' }, { type: 'water', tank: 'Wing' }],
      limits: false,
    },
  }}
/>
<Story name="Inactive configuration" args={{ centerOfGravity: null }} />
<Story
  name="Unknown limits"
  args={{
    configuration: {
      ...configuration,
      centerOfGravityLimits: null,
      presetCenterOfGravityLimits: null,
    },
    centerOfGravity: null,
  }}
/>
