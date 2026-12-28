<script module lang="ts">
  import preview from '../../.storybook/preview';
  import FlightsSettings from './FlightsSettings.svelte';

  const { Story } = preview.meta({
    title: 'Screens/FlightsSettings',
    component: FlightsSettings,
    args: {
      engineNoise: true,
      setEngineNoise: async () => {},
      microphoneAccess: true,
    },
  });
</script>

<Story name="Engine noise on" />
<Story name="Engine noise off" args={{ engineNoise: false }} />
<Story name="Without access to the microphone" args={{ microphoneAccess: false }} />
