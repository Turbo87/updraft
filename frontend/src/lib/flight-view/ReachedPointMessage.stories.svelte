<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import ReachedPointMessage from './ReachedPointMessage.svelte';

  const time = { unixMilliseconds: new Date(2026, 5, 1, 16, 20, 41).getTime() };

  const { Story } = preview.meta({
    title: 'Flight View/ReachedPointMessage',
    component: ReachedPointMessage,
    args: { point: { index: 1, count: 4, time } },
  });
</script>

<Story name="Turnpoint" />
<Story name="Finish" args={{ point: { index: 3, count: 4, time } }} />
