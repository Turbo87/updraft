<script module lang="ts">
  import { fleetFixture, NO_FUEL } from '#lib/aircraft.fixture.js';
  import { loadFixture, takeoffMassFixture } from '#lib/load.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../.storybook/preview';
  import FuelScreen from './FuelScreen.svelte';

  const [ls8] = fleetFixture().aircraft;
  const aircraft = {
    ...ls8!,
    engine: { type: 'selfLaunch' as const, drive: 'petrol' as const },
    fuel: { capacityLiters: 22, consumptionLitersPerHour: 20, armMeters: 0.335 },
    fuelOnBoardLiters: 15,
  };

  const { Story } = preview.meta({
    title: 'Screens/Flight setup fuel',
    component: FuelScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft,
      load: loadFixture({
        takeoffMass: takeoffMassFixture([
          { part: { type: 'baggage' }, kilograms: 5 },
          { part: { type: 'fuel' }, kilograms: 11.4 },
          { part: { type: 'water', tank: 'Wing' }, kilograms: 60 },
        ]),
      }),
      wingLoading: 40.4,
      units: metricUnits,
      onChange: async () => {},
      onEnterCapacity: () => {},
      onEnterValue: () => {},
    },
  });
</script>

<Story name="Known capacity" />
<Story
  name="Unknown capacity"
  args={{
    aircraft: { ...aircraft, fuel: NO_FUEL },
    load: loadFixture({ takeoffMass: takeoffMassFixture() }),
  }}
/>
