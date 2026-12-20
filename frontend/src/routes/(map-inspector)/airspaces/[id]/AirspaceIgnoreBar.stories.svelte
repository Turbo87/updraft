<script module lang="ts">
  import { action } from 'storybook/actions';

  import preview from '../../../../../.storybook/preview';
  import AirspaceIgnoreBar from './AirspaceIgnoreBar.svelte';

  const { Story } = preview.meta({
    title: 'Airspace details/AirspaceIgnoreBar',
    component: AirspaceIgnoreBar,
    args: {
      locale: 'en',
      onIgnore: action('ignore'),
      onUndo: action('undo'),
    },
    parameters: {
      docs: {
        description: {
          component:
            'The ignore bar is the action bar of the airspace details. It ignores the warnings of the airspace for 5 minutes, for the rest of the day, or always, without a confirmation. It then shows how long the warnings are ignored and a button to undo this. The bar ignores taps for 600 ms after each change, so that an accidental second tap has no effect.',
        },
      },
    },
  });
</script>

<Story name="Not ignored" />
<Story
  name="Ignored for 5 minutes"
  args={{ ignored: { duration: '5min', until: new Date(2026, 5, 1, 14, 35) } }}
/>
<Story name="Ignored today" args={{ ignored: { duration: 'today' } }} />
<Story name="Ignored always" args={{ ignored: { duration: 'always' } }} />
<Story name="Disabled" args={{ disabled: true }} />
