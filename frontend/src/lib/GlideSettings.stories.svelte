<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { aircraftFixture } from './aircraft.fixture.js';
  import GlideSettings from './GlideSettings.svelte';

  const { Story } = defineMeta({
    title: 'Screens/GlideSettings',
    component: GlideSettings,
    args: {
      aircraft: aircraftFixture(),
      arrivalReserve: 200,
      altitudeUnit: 'm',
      setArrivalReserve: async () => {},
      getPresets: async () => [
        { presetId: 'ls-8', configurationId: '15m', name: 'LS 8, 15 m' },
        { presetId: 'ls-8', configurationId: '18m', name: 'LS 8, 18 m' },
      ],
      setPreset: async () => {},
    },
  });
</script>

<Story name="Default" />
<Story name="Feet" args={{ altitudeUnit: 'ft' }} />
<Story name="Selected polar" args={{ aircraft: aircraftFixture('ls-8', '18m') }} />
<Story name="Unknown preset" args={{ aircraft: aircraftFixture('unknown') }} />
<Story
  name="Catalog unavailable"
  args={{
    getPresets: async () => {
      throw new Error('Driver stopped');
    },
  }}
/>
