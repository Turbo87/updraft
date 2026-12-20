<script module lang="ts">
  import { fleetFixture, NO_FUEL } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import EngineScreen from './EngineScreen.svelte';

  const [ls8] = fleetFixture().aircraft;
  const engine = { type: 'selfLaunch' as const, drive: 'petrol' as const };
  const fuel = { capacityLiters: 22, consumptionLitersPerHour: 20, armMeters: 0.335 };
  const aircraft = { ...ls8!, engine, presetEngine: engine, fuel, presetFuel: fuel };

  const { Story } = preview.meta({
    title: 'Screens/Aircraft engine',
    component: EngineScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft,
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the aircraft',
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story
  name="Own values"
  args={{ aircraft: { ...aircraft, fuel: { ...fuel, capacityLiters: 30, armMeters: -0.2 } } }}
/>
<Story
  name="Electric"
  args={{ aircraft: { ...aircraft, engine: { type: 'sustainer', drive: 'electric' } } }}
/>
<Story
  name="Unknown"
  args={{
    aircraft: { ...ls8!, engine: null, presetEngine: null, fuel: NO_FUEL, presetFuel: NO_FUEL },
  }}
/>
