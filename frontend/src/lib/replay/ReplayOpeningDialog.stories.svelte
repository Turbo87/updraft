<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import ReplayOpeningDialog from './ReplayOpeningDialog.svelte';

  const { Story } = preview.meta({
    title: 'Components/ReplayOpeningDialog',
    component: ReplayOpeningDialog,
    args: {
      opening: { fileName: 'Flight.igc', error: null },
      onCancel: () => {},
      onChooseAnother: () => {},
    },
  });
</script>

<Story name="Opening" />
<Story name="Failed" args={{ opening: { fileName: 'Flight.igc', error: 'unusable' } }} />
<Story
  name="Several Sections"
  args={{ opening: { fileName: 'two-sections.pcapng', error: 'severalSections' } }}
/>
<Story
  name="No Data"
  args={{ opening: { fileName: '2026-12-09T14-03-27Z.pcapng.gz', error: 'noData' } }}
/>
