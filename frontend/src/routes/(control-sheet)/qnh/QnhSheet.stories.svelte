<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../../.storybook/preview';
  import QnhSheet from './QnhSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/QnhSheet',
    component: QnhSheet,
    render: template,
    args: { qnh: 1013, setQnh: async () => {}, onCoveredArea: () => {}, onClose: () => {} },
  });
</script>

{#snippet template(args: ComponentProps<typeof QnhSheet>)}
  <div class="map-placeholder"><QnhSheet {...args} /></div>
{/snippet}

<Story name="Default" />
<Story name="Highest QNH" args={{ qnh: 1100 }} />
<Story
  name="Failed change"
  args={{
    setQnh: async () => {
      throw new Error('Could not change the QNH');
    },
  }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 20rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
