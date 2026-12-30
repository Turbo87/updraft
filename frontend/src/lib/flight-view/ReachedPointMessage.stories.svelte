<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import ReachedPointMessage from './ReachedPointMessage.svelte';

  const time = { unixMilliseconds: new Date(2026, 5, 1, 16, 20, 41).getTime() };

  const finish = {
    index: 3,
    count: 4,
    ruleSet: 'racing' as const,
    time,
    taskSpeed: 27.2,
    belowMinimumMeters: null,
  };

  const { Story } = preview.meta({
    title: 'Flight View/ReachedPointMessage',
    component: ReachedPointMessage,
    args: { point: { ...finish, index: 1 }, speedUnit: 'km/h', altitudeUnit: 'm' },
  });
</script>

<Story name="Turnpoint" />
<Story name="Area" args={{ point: { ...finish, index: 1, ruleSet: 'aat' } }} />
<Story name="Finish" args={{ point: finish }} />
<Story name="Finish of an AAT" args={{ point: { ...finish, ruleSet: 'aat', taskSpeed: null } }} />
<Story
  name="Finish below the minimum height"
  args={{ point: { ...finish, belowMinimumMeters: 30 } }}
/>
