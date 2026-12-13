<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import MainMenuScreen from './MainMenuScreen.svelte';

  const { Story } = defineMeta({
    title: 'Screens/Main menu',
    component: MainMenuScreen,
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'Use the Main Menu as the direct entry from the Flight View. One card groups the flight pages, the aircraft, and the QNH, which opens a sheet over the Flight View. One card opens Settings, Debug recordings, and About. Show the build date. Keep it visible as an em dash when its data is unavailable. New flight is always available, because it also resets the values of the day.',
        },
      },
    },
  });
</script>

<Story name="Current values" asChild>
  <div class="main-menu-story">
    <MainMenuScreen
      aircraft="D-0008"
      qnh={1013}
      onOpenQnh={() => {}}
      buildDate="15 Aug 2026"
      onNewFlight={() => {}}
      onQuit={() => {}}
    />
  </div>
</Story>
<Story name="Unknown values" asChild>
  <div class="main-menu-story">
    <MainMenuScreen qnh={1013} onOpenQnh={() => {}} onNewFlight={() => {}} />
  </div>
</Story>

<style>
  .main-menu-story {
    height: 100vh;
  }
</style>
