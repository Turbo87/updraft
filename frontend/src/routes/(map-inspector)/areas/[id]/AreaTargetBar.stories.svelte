<script module lang="ts">
  import { action } from 'storybook/actions';

  import { TapLock } from '#lib/tap-lock.js';
  import preview from '../../../../../.storybook/preview';
  import AreaTargetBar from './AreaTargetBar.svelte';

  const { Story } = preview.meta({
    title: 'Area details/AreaTargetBar',
    component: AreaTargetBar,
    args: {
      manual: false,
      tapLock: new TapLock(),
      onManualChange: action('manual change'),
      onPrevious: action('previous'),
      onNext: action('next'),
    },
    parameters: {
      docs: {
        description: {
          component:
            'The target bar is the action bar of the area details. The switch tells whether the target of the area is automatic or manual, and changes this. The arrows open the details of the previous and of the next area. In a narrow side panel, the switch has its own row.',
        },
      },
    },
  });
</script>

<Story name="Automatic" />
<Story name="Fixed" args={{ manual: true }} />
<Story name="Only area" args={{ onPrevious: undefined, onNext: undefined }} />
<Story name="During a seek" args={{ disabled: true }} />
<Story name="Narrow panel">
  {#snippet template(args)}
    <div style="width: 280px">
      <AreaTargetBar {...args} />
    </div>
  {/snippet}
</Story>
