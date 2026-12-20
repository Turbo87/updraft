<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import EquipmentScreen from './EquipmentScreen.svelte';

  const [aircraft, ask21] = fleetFixture().aircraft;

  const { Story } = preview.meta({
    title: 'Screens/Aircraft equipment and ballast',
    component: EquipmentScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft: aircraft!,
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
  args={{
    aircraft: {
      ...ask21!,
      equipment: [
        { item: { name: 'Battery A', mass: 3.5, armMeters: null }, onBoard: true },
        {
          item: { name: 'Oxygen bottle behind the rear seat', mass: 5.4, armMeters: 0.65 },
          onBoard: false,
        },
      ],
      trimBallast: [
        {
          ballast: { name: 'Nose', maxMass: 12, pieceMass: 1, armMeters: -1.64 },
          pieces: 0,
          maxPieces: 12,
        },
        {
          ballast: { name: 'Fin', maxMass: 12, pieceMass: 1.2, armMeters: 5.4 },
          pieces: 0,
          maxPieces: 10,
        },
      ],
    },
  }}
/>
<Story
  name="Nothing"
  args={{
    aircraft: {
      ...aircraft!,
      equipment: [],
      presetEquipment: [],
      trimBallast: [],
      presetTrimBallast: [],
    },
  }}
/>
<Story
  name="Pounds and inches"
  args={{ units: { ...metricUnits, mass: 'lb', centerOfGravity: 'in' } }}
/>
