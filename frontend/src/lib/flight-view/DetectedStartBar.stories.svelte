<script module lang="ts">
  import { action } from 'storybook/actions';

  import preview from '../../../.storybook/preview';
  import DetectedStartBar from './DetectedStartBar.svelte';

  const { Story } = preview.meta({
    title: 'Flight View/DetectedStartBar',
    component: DetectedStartBar,
    args: {
      start: { unixMilliseconds: new Date(2026, 5, 1, 13, 4, 27).getTime() },
      onAccept: async () => action('accept')(),
      onIgnore: async () => action('ignore')(),
    },
  });
</script>

<Story name="Start detected" />
<Story
  name="Above the limits"
  args={{ problems: ['30\u00a0m too high', '12\u00a0km/h too fast'] }}
/>
<Story
  name="Accept fails"
  args={{ onAccept: () => Promise.reject(new Error('No start detected')) }}
/>

<!-- The width beside the Return to position control on a phone with 360 px. -->
<Story name="Narrow">
  {#snippet template(args)}
    <div style:width="264px"><DetectedStartBar {...args} /></div>
  {/snippet}
</Story>
