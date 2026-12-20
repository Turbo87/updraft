<script module lang="ts">
  import preview from '../../.storybook/preview';
  import GlideSettings from './GlideSettings.svelte';

  const { Story } = preview.meta({
    title: 'Screens/GlideSettings',
    component: GlideSettings,
    args: {
      arrivalReserve: 200,
      altitudeUnit: 'm',
      setArrivalReserve: async () => {},
    },
  });
</script>

<Story name="Default" />
<Story name="Feet" args={{ altitudeUnit: 'ft' }} />
