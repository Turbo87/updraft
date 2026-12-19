<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import ReplayOpeningDialog from './ReplayOpeningDialog.svelte';

  const { Story } = defineMeta({
    title: 'Components/ReplayOpeningDialog',
    component: ReplayOpeningDialog,
    args: {
      opening: { fileName: 'Flight.igc', failed: false },
      onCancel: () => {},
      onChooseAnother: () => {},
    },
  });
</script>

<Story name="Opening" />
<Story name="Failed" args={{ opening: { fileName: 'Flight.igc', failed: true } }} />
