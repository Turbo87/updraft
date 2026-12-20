<script module lang="ts">
  import { ls8SuggestionsFixture } from '#lib/aircraft-presets.fixture.js';
  import { aircraftFixture, fleetFixture } from '#lib/aircraft.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import IdentityScreen from './IdentityScreen.svelte';

  const ls8 = fleetFixture().aircraft[0]!;

  const { Story } = preview.meta({
    title: 'Screens/Aircraft identity',
    component: IdentityScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft: ls8,
      otherRegistrations: ['D-0021'],
      records: [],
      flarmRadioIds: [],
      onChange: async () => {},
    },
  });
</script>

<Story name="Complete" />
<Story name="Example aircraft" args={{ aircraft: aircraftFixture().aircraft[0]! }} />
<Story
  name="Suggestions and an own type"
  args={{
    aircraft: { ...ls8, typeName: 'LS 8-a', radioIds: ['3E0008'] },
    records: ls8SuggestionsFixture().records,
  }}
/>
<Story name="Connected FLARM" args={{ flarmRadioIds: ['DD0008'] }} />
<Story
  name="Connected FLARM with another ID"
  args={{ aircraft: { ...ls8, radioIds: ['3E0008'] }, flarmRadioIds: ['DD1234'] }}
/>
