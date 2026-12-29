<script module lang="ts">
  import { action } from 'storybook/actions';

  import { engineRunFixture } from '#lib/engine-run.fixture.js';
  import preview from '../../../.storybook/preview';
  import EngineRunBar from './EngineRunBar.svelte';

  const START = new Date(2026, 5, 1, 14, 32, 5).getTime();
  const STOPPED = engineRunFixture(START, START + 250_000);

  const { Story } = preview.meta({
    title: 'Flight View/EngineRunBar',
    component: EngineRunBar,
    args: {
      prompt: { run: STOPPED, removed: false, since: performance.now() - 20_000 },
      onConfirm: action('confirm'),
      onRemove: action('remove'),
      onUndo: action('undo'),
    },
  });
</script>

<Story
  name="Engine running"
  args={{
    prompt: { run: engineRunFixture(START, null), removed: false, since: performance.now() },
  }}
/>
<Story name="Engine stopped" />
<Story name="Removed" args={{ prompt: { run: STOPPED, removed: true, since: 0 } }} />

<!-- The width beside the Return to position control on a phone with 360 px. -->
<Story name="Narrow">
  {#snippet template(args)}
    <div style:width="264px"><EngineRunBar {...args} /></div>
  {/snippet}
</Story>
