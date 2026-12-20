<script module lang="ts">
  import { aircraftFixture, fleetFixture } from '#lib/aircraft.fixture.js';
  import preview from '../../../.storybook/preview';
  import AircraftListScreen from './AircraftListScreen.svelte';

  const fleet = fleetFixture();
  const [ls8, ask21] = fleet.aircraft;
  const longNames = {
    ...ls8!,
    id: 'long',
    registration: 'D-KXXL',
    competitionId: 'XXL',
    typeName: 'Standard Cirrus CS 11-75 L',
    configurations: ls8!.configurations.map((configuration, index) => ({
      ...configuration,
      name: ['Standard tips', '18 m competition winglets'][index]!,
    })),
  };
  const unknown = {
    ...ask21!,
    id: 'unknown',
    registration: 'D-0099',
    typeName: null,
    presetTypeName: null,
  };

  const { Story } = preview.meta({
    title: 'Screens/Aircraft list',
    component: AircraftListScreen,
    parameters: { layout: 'fullscreen' },
    args: { aircraft: fleet, onSelect: async () => {}, onAdd: () => {} },
  });
</script>

<Story name="Several aircraft" />
<Story name="New installation" args={{ aircraft: aircraftFixture() }} />
<Story
  name="Long names and an unknown type"
  args={{ aircraft: { ...fleet, aircraft: [...fleet.aircraft, longNames, unknown] } }}
/>
