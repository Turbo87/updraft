<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { centerOfGravityFixture } from '#lib/center-of-gravity.fixture.js';
  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import { loadFixture, takeoffMassFixture } from '#lib/load.fixture.js';
  import { pilotsFixture } from '#lib/pilots.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import FlightSetupScreen from './FlightSetupScreen.svelte';

  const aircraft = fleetFixture().aircraft[0]!;
  const performance = glidePerformanceFixture({
    water: [
      { name: 'Wing', capacityLiters: 190, liters: 150 },
      { name: 'Tail', capacityLiters: 5.5, liters: 4 },
    ],
    wingLoadingKilogramsPerSquareMeter: 47.8,
  });

  const { Story } = defineMeta({
    title: 'Screens/Flight setup',
    component: FlightSetupScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft,
      configurationId: aircraft.configurations[0]!.id,
      pilot: pilotsFixture().pilots[0]!,
      load: loadFixture(),
      performance: glidePerformanceFixture(),
      units: metricUnits,
      onEnterValue: () => {},
    },
  });
</script>

<Story name="Unknown takeoff mass" />
<Story
  name="Takeoff mass"
  args={{
    performance,
    load: loadFixture({
      takeoffMass: takeoffMassFixture([
        { part: { type: 'water', tank: 'Wing' }, kilograms: 150 },
        { part: { type: 'water', tank: 'Tail' }, kilograms: 4 },
      ]),
    }),
  }}
/>
<Story
  name="Typical empty mass"
  args={{
    performance: glidePerformanceFixture({ wingLoadingKilogramsPerSquareMeter: 33.1 }),
    load: loadFixture({ takeoffMass: { ...takeoffMassFixture(), emptyMassFromPreset: true } }),
  }}
/>
<Story
  name="Too heavy"
  args={{
    performance,
    load: loadFixture({
      baggage: 30,
      takeoffMass: takeoffMassFixture([
        { part: { type: 'baggage' }, kilograms: 30 },
        { part: { type: 'water', tank: 'Wing' }, kilograms: 150 },
        { part: { type: 'water', tank: 'Tail' }, kilograms: 4 },
      ]),
    }),
  }}
/>
<Story
  name="Center of gravity"
  args={{
    performance,
    load: loadFixture({
      takeoffMass: { ...takeoffMassFixture(), centerOfGravity: centerOfGravityFixture() },
    }),
  }}
/>
<Story
  name="Center of gravity too far aft during the dump"
  args={{
    performance,
    load: loadFixture({
      takeoffMass: {
        ...takeoffMassFixture(),
        centerOfGravity: centerOfGravityFixture({
          dump: { ...centerOfGravityFixture().dump!, problem: 'tooFarAft' },
        }),
      },
    }),
  }}
/>
