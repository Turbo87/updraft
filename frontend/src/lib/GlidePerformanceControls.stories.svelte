<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import GlidePerformanceControls from './GlidePerformanceControls.svelte';

  const { Story } = defineMeta({
    title: 'Settings/Flight controls',
    component: GlidePerformanceControls,
    args: {
      ballast: 0,
      setBallast: async () => {},
    },
  });
</script>

<Story name="Default" />
<Story name="Ballast" args={{ ballast: 100 }} />
