<script module lang="ts">
  import preview from '../../.storybook/preview';
  import VarioSettings from './VarioSettings.svelte';

  const { Story } = preview.meta({
    title: 'Screens/VarioSettings',
    component: VarioSettings,
    args: {
      audioVario: false,
      setAudioVario: async () => {},
      method: 'smoothed20s',
      setMethod: async () => {},
      energyCompensation: true,
      setEnergyCompensation: async () => {},
    },
  });
</script>

<Story name="Smoothed twenty second average" />
<Story name="Audio vario on" args={{ audioVario: true }} />
<Story name="Normalized EMA" args={{ method: 'normalizedEma' }} />
<Story name="Twenty second average" args={{ method: 'average20s' }} />
<Story name="Thirty second average" args={{ method: 'average30s' }} />

<Story name="Compensation disabled" args={{ energyCompensation: false }} />
