<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../.storybook/preview';
  import Card from './Card.svelte';
  import SwitchRow from './SwitchRow.svelte';

  const { Story } = preview.meta({
    title: 'Components/SwitchRow',
    component: SwitchRow,
    args: { label: 'Debug panel', checked: false, onChange: async () => {} },
    parameters: {
      docs: {
        description: {
          component:
            'Use a switch row for a value that changes with one tap, without a save button. The containing Card owns the surface. The full row is the target. The switch shows the saved value, so it moves only after the change succeeds.',
        },
      },
    },
  });

  type Args = ComponentProps<typeof SwitchRow>;
</script>

{#snippet template(args: Args)}
  <Card><SwitchRow {...args} /></Card>
{/snippet}

<Story name="Off" {template} />
<Story name="On" args={{ checked: true }} {template} />
<Story name="Description" args={{ description: 'It covers a part of the map.' }} {template} />
