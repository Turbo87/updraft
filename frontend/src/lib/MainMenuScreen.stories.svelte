<script module lang="ts">
  import preview from '../../.storybook/preview';
  import MainMenuScreen from './MainMenuScreen.svelte';

  const { Story } = preview.meta({
    title: 'Screens/Main menu',
    component: MainMenuScreen,
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'Use the Main Menu as the direct entry from the Flight View. The first card shows the values of the day, which open a sheet over the Flight View. MC, bugs, and the water open the same sheet. One card groups the flight pages and the aircraft. One card opens Pilot, Settings, and About, and in developer mode also Developer. Show the build date. Keep it visible as an em dash when its data is unavailable. New flight is always available, because it also resets the values of the day.',
        },
      },
    },
  });
</script>

<Story name="Current values" asChild>
  <div class="main-menu-story">
    <MainMenuScreen
      aircraft={{ registration: 'D-0008', summary: 'LS 8, 18 m' }}
      pilot="Otto"
      macCready={{ value: '1.5', unit: 'm/s' }}
      bugs={10}
      water={{ value: '128', unit: 'L' }}
      onOpenPerformance={() => {}}
      qnh={1013}
      onOpenQnh={() => {}}
      onOpenTask={() => {}}
      onOpenWeather={() => {}}
      buildDate="15 Aug 2026"
      onOpenReplay={() => {}}
      onNewFlight={() => {}}
      onQuit={() => {}}
    />
  </div>
</Story>
<Story name="Unknown values" asChild>
  <div class="main-menu-story">
    <MainMenuScreen
      macCready={{ value: '0.0', unit: 'm/s' }}
      bugs={0}
      water={null}
      onOpenPerformance={() => {}}
      qnh={1013}
      onOpenQnh={() => {}}
      onOpenTask={() => {}}
      onOpenWeather={() => {}}
      onOpenReplay={() => {}}
      onNewFlight={() => {}}
    />
  </div>
</Story>
<Story name="Developer mode" asChild>
  <div class="main-menu-story">
    <MainMenuScreen
      developerMode
      macCready={{ value: '0.0', unit: 'm/s' }}
      bugs={0}
      water={null}
      onOpenPerformance={() => {}}
      qnh={1013}
      onOpenQnh={() => {}}
      onOpenTask={() => {}}
      onOpenWeather={() => {}}
      onOpenReplay={() => {}}
      onNewFlight={() => {}}
    />
  </div>
</Story>

<style>
  .main-menu-story {
    height: 100vh;
  }
</style>
