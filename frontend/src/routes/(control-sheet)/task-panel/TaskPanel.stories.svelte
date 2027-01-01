<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import {
    localTime,
    publishedTaskFixture,
    taskTimingFixture,
    taskValuesFixture,
  } from '#lib/task/task.fixture.js';
  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import preview from '../../../../.storybook/preview';
  import TaskPanel from './TaskPanel.svelte';

  const PLACES = [
    { name: 'Aachen Merzbrueck', latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
    { name: 'Siegen', latitudeDegrees: 50.708, longitudeDegrees: 8.083 },
    { name: 'Trier', latitudeDegrees: 49.863, longitudeDegrees: 6.789 },
    { name: 'Aachen Merzbrueck', latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
  ];
  const points = PLACES.map((place, id): TaskPoint => ({
    id,
    target: { type: 'waypoint', elevationMeters: 190, ...place },
  }));
  const start = localTime(13, 4, 27);
  const timing = taskTimingFixture({
    elapsedSeconds: 5_279,
    speedMetersPerSecond: 27.5,
    lastHourSpeedMetersPerSecond: 28.9,
  });
  const values = taskValuesFixture({
    distanceMeters: 381_400,
    remainingDistance: { meters: 236_200, stale: false },
    arrival: { marginMeters: -5_640, stale: false },
    predictedFinish: { time: localTime(16, 12, 27), durationSeconds: 11_280, stale: false },
    lastStart: start,
    timing,
  });
  const onTask = publishedTaskFixture({
    points,
    target: 2,
    progress: { reached: [start, localTime(14, 31), null, null] },
  });

  const { Story } = preview.meta({
    title: 'Components/TaskPanel',
    component: TaskPanel,
    render: template,
    args: {
      task: onTask,
      values,
      distanceUnit: 'km',
      altitudeUnit: 'm',
      speedUnit: 'km/h',
      altitude: { altitudeMslMeters: 1530, stale: false },
      gps: { groundSpeedMetersPerSecond: 32.8, stale: false },
      guiding: true,
      onSelect: async () => {},
      onFly: async () => true,
      onEdit: () => {},
      onMoveTarget: () => {},
      onCoveredArea: () => {},
      onClose: () => {},
    },
  });
</script>

{#snippet template(args: ComponentProps<typeof TaskPanel>)}
  <div class="map-placeholder"><TaskPanel {...args} /></div>
{/snippet}

<Story name="On the task" />
<Story
  name="On the final glide"
  args={{
    task: { ...onTask, target: 3 },
    values: {
      ...values,
      remainingDistance: { meters: 41_300, stale: false },
      arrival: { marginMeters: 320, stale: false },
      predictedFinish: { time: localTime(14, 49, 10), durationSeconds: 6_283, stale: false },
    },
  }}
/>
<Story
  name="Before the start"
  args={{
    task: { ...onTask, target: 0, progress: { reached: [null, null, null, null] } },
    values: { ...values, lastStart: null, timing: null },
  }}
/>
<Story
  name="Before the start with limits"
  args={{
    task: {
      ...onTask,
      target: 0,
      progress: { reached: [null, null, null, null] },
      rules: {
        ...onTask.rules,
        maximumStartHeightMeters: 1500,
        maximumStartSpeedMetersPerSecond: 170 / 3.6,
      },
    },
    values: { ...values, lastStart: null, timing: null },
  }}
/>
<Story
  name="After a start above the limits"
  args={{
    values: {
      ...values,
      aboveMaximumStartHeightMeters: 30,
      aboveMaximumStartSpeedMetersPerSecond: 12 / 3.6,
    },
  }}
/>
<Story
  name="Without a start"
  args={{
    values: {
      ...values,
      predictedFinish: { time: localTime(16, 12, 27), durationSeconds: null, stale: false },
      lastStart: null,
      timing: null,
    },
  }}
/>
<Story
  name="Goto another target with a stale position"
  args={{
    guiding: false,
    values: {
      ...values,
      remainingDistance: { meters: 236_200, stale: true },
      arrival: { marginMeters: -5_640, stale: true },
      predictedFinish: { time: localTime(16, 12, 27), durationSeconds: 11_280, stale: true },
      timing: { ...timing, stale: true },
    },
  }}
/>
<Story
  name="After the finish"
  args={{
    task: {
      ...onTask,
      target: null,
      progress: { reached: [start, localTime(14, 31), null, localTime(16, 58, 3)] },
    },
    values: {
      ...values,
      remainingDistance: null,
      arrival: null,
      predictedFinish: null,
      belowMinimumFinishHeightMeters: 30,
      timing: taskTimingFixture({ elapsedSeconds: 14_016, speedMetersPerSecond: 27.2 }),
    },
  }}
/>
<Story
  name="AAT before the start"
  args={{
    task: {
      ...onTask,
      target: 0,
      progress: { reached: [null, null, null, null] },
      rules: {
        ...AAT_RULES,
        maximumStartHeightMeters: 1500,
        maximumStartSpeedMetersPerSecond: 170 / 3.6,
      },
      zones: AAT_ZONES,
    },
    values: { ...values, lastStart: null, timing: null },
  }}
/>
<Story
  name="AAT after an early finish"
  args={{
    task: {
      ...onTask,
      rules: AAT_RULES,
      target: null,
      progress: { reached: [start, localTime(14, 31), localTime(15, 7), localTime(15, 58, 28)] },
    },
    values: taskValuesFixture({
      distanceMeters: 351_800,
      lastStart: start,
      timing: taskTimingFixture({ elapsedSeconds: 10_441, speedMetersPerSecond: 32.6 }),
    }),
  }}
/>
<Story name="AAT" args={{ task: { ...onTask, rules: AAT_RULES } }} />

<style>
  .map-placeholder {
    position: relative;
    height: 20rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
