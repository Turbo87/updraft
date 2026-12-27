<!--
@component
Shows what a task is: its drawing, its distance and shape, its rules, and its turnpoints.
-->

<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { ListedTask } from './task-list';

  import { m } from '#lib/paraglide/messages.js';
  import { rulesText } from '#lib/task/rules.js';
  import { dayText, routeText, taskTitle, turnpointsText } from './task-list';
  import TaskSketch from './TaskSketch.svelte';

  type Props = {
    task: ListedTask;
    /** Whether the name of the task shows as the title. */
    named?: boolean;
    /** Whether the task is the open one. It shows this instead of the day of the last edit. */
    active: boolean;
    distanceUnit: DistanceUnit;
    /** The Unix milliseconds that tell which day is today. */
    now: number;
  };

  let { task, named = false, active, distanceUnit, now }: Props = $props();

  const route = $derived(routeText(task, distanceUnit));
  const title = $derived(named ? taskTitle(task, distanceUnit) : route);
  const turnpoints = $derived(turnpointsText(task));
</script>

<span class="summary">
  <TaskSketch points={task.points} />
  <span class="text">
    <span class="title">{title}</span>
    {#if named && task.name}<span>{route}</span>{/if}
    <span>
      {#if active}
        <strong>
          <span class="i-mdi-navigation" aria-hidden="true"></span>
          {m.task_active()}
        </strong> ·
      {/if}
      {rulesText(task.rules)}
      {#if !active && task.editedAt !== undefined}· {dayText(task.editedAt, now)}{/if}
    </span>
    {#if turnpoints}<span class="turnpoints">{turnpoints}</span>{/if}
  </span>
</span>

<style>
  .summary {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
    overflow-wrap: anywhere;
  }

  .title {
    color: var(--color-text);
    font: var(--text-row-label);
  }

  .turnpoints {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    color: var(--color-success-text);
    font-weight: 700;
  }

  strong span {
    display: inline-block;
    vertical-align: -0.125em;
  }
</style>
