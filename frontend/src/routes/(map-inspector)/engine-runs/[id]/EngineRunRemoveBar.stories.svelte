<script module lang="ts">
  import { action } from 'storybook/actions';

  import preview from '../../../../../.storybook/preview';
  import EngineRunRemoveBar from './EngineRunRemoveBar.svelte';

  const { Story } = preview.meta({
    title: 'Engine run details/EngineRunRemoveBar',
    component: EngineRunRemoveBar,
    args: { removed: false, onChange: action('change') },
    parameters: {
      docs: {
        description: {
          component:
            'The remove bar is the action bar of the engine run details. It removes the engine run without a confirmation, and then shows a button to undo this. The bar ignores taps for 600 ms after each change, so that an accidental second tap has no effect.',
        },
      },
    },
  });
</script>

<Story name="Not removed" />
<Story name="Removed" args={{ removed: true }} />
