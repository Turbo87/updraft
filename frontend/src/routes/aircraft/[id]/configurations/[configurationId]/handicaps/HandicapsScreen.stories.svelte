<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import preview from '../../../../../../../.storybook/preview';
  import HandicapsScreen from './HandicapsScreen.svelte';

  const configuration = fleetFixture().aircraft[0]!.configurations[0]!;

  const { Story } = preview.meta({
    title: 'Screens/Aircraft handicaps',
    component: HandicapsScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      configuration,
      subtitle: 'D-0008, 15 m',
      backHref: '/aircraft',
      backLabel: 'Back to the configuration',
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story
  name="Own values"
  args={{ configuration: { ...configuration, dmstIndex: 107.5, olcHandicap: 106 } }}
/>
<Story
  name="Not in the preset"
  args={{
    configuration: {
      ...configuration,
      dmstIndex: null,
      presetDmstIndex: null,
      olcHandicap: null,
      presetOlcHandicap: null,
    },
  }}
/>
