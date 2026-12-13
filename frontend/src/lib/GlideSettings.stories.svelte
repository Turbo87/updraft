<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import GlideSettings from './GlideSettings.svelte';

  const { Story } = defineMeta({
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
