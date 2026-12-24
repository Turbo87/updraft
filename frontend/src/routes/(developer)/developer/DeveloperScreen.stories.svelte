<script module lang="ts">
  import { settingsFixture } from '#lib/settings.fixture.js';
  import preview from '../../../../.storybook/preview';
  import DeveloperScreen from './DeveloperScreen.svelte';

  const { Story } = preview.meta({
    title: 'Screens/Developer',
    component: DeveloperScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      settings: settingsFixture(),
      ognStatus: {
        state: { type: 'working' },
        lastSuccess: { unixMilliseconds: Date.now() - 2_000, reports: 142 },
      },
      canDisable: true,
      changeSetting: async () => {},
    },
  });
</script>

<Story name="All options off" />
<Story
  name="All options on"
  args={{
    settings: settingsFixture({
      debugPanel: true,
      tileBoundaries: true,
      hitAreas: true,
      collisionBoxes: true,
      mapPadding: true,
      overdraw: true,
      continuousRedraw: true,
    }),
  }}
/>
<Story name="Debug or nightly build" args={{ canDisable: false }} />
