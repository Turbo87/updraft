<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { takeoffMassFixture } from '#lib/load.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import EquipmentOnBoardScreen from './EquipmentOnBoardScreen.svelte';

  const [ls8, ask21] = fleetFixture().aircraft;
  const [front, fin] = ls8!.presetEquipment;
  const aircraft = {
    ...ls8!,
    equipment: [
      { item: front!, onBoard: false },
      { item: fin!, onBoard: true },
      {
        item: { name: 'Oxygen bottle behind the seat', mass: 5.4, armMeters: null },
        onBoard: true,
      },
    ],
    trimBallast: [{ ballast: ls8!.presetTrimBallast[0]!, pieces: 2, maxPieces: 3 }],
  };

  const { Story } = defineMeta({
    title: 'Screens/Equipment on board',
    component: EquipmentOnBoardScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft,
      takeoffMass: takeoffMassFixture([
        { part: { type: 'equipment', name: 'Fin battery' }, kilograms: 2.7 },
        { part: { type: 'equipment', name: 'Oxygen bottle behind the seat' }, kilograms: 5.4 },
        { part: { type: 'trimBallast', name: 'Nose' }, kilograms: 5 },
        { part: { type: 'water', tank: 'Wing' }, kilograms: 50 },
      ]),
      wingLoading: 39.1,
      units: metricUnits,
      onChange: async () => {},
      onEnterEmptyMass: () => {},
    },
  });
</script>

<Story name="Equipment and trim ballast" />
<Story name="Only trim ballast" args={{ aircraft: ask21!, takeoffMass: takeoffMassFixture() }} />
<Story name="Pounds" args={{ units: { ...metricUnits, mass: 'lb' } }} />
