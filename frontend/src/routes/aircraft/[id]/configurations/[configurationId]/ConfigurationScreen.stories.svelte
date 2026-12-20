<script module lang="ts">
  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import ConfigurationScreen from './ConfigurationScreen.svelte';

  const ls8 = fleetFixture().aircraft[0]!;
  const [ls815m, ls818m] = ls8.configurations;
  const renamed = { ...ls818m!, name: 'Competition' };
  const unnamed = {
    ...ls818m!,
    presetConfigurationId: null,
    name: null,
    presetName: null,
    presetPolar: null,
  };

  const { Story } = preview.meta({
    title: 'Screens/Aircraft configuration',
    component: ConfigurationScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft: ls8,
      configuration: ls818m!,
      active: false,
      units: metricUnits,
      onChange: async () => {},
      onRemove: async () => {},
    },
  });
</script>

<Story name="Name from the preset" />
<Story name="Active" args={{ configuration: ls815m!, active: true }} />
<Story
  name="Own name"
  args={{ aircraft: { ...ls8, configurations: [ls815m!, renamed] }, configuration: renamed }}
/>
<Story
  name="Without a name"
  args={{ aircraft: { ...ls8, configurations: [ls815m!, unnamed] }, configuration: unnamed }}
/>
