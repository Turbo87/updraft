<script lang="ts">
  import type { FeatureCollection, Point } from 'geojson';
  import type { GeoJSONSource } from 'maplibre-gl';
  import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
  import type { WaypointFeature, WaypointProperties } from '#lib/waypoints.js';

  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import NavigateButton from '#lib/NavigateButton.svelte';
  import { waypointTarget } from '#lib/navigation-target.js';
  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import ReplayTaskNotice from '#lib/replay/ReplayTaskNotice.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';

  const { client, navigation, mapState, replay, waypoints } = getAppContext();
  const task = $derived(navigation.task);
  let available = $state.raw<WaypointFeature[]>([]);
  let query = $state('');
  let busy = $state(false);
  let error = $state(false);
  let notSaved = $state(false);
  let confirmingStop = $state(false);
  let loadError = $state(false);
  let retryCount = $state(0);
  $effect(() => {
    let map = mapState.map;
    void waypoints.current.generation;
    void retryCount;
    let active = true;
    available = [];
    loadError = mapState.waypointSourceStatus === 'failed';
    async function load() {
      let source = map?.getSource<GeoJSONSource>('waypoints');
      if (!source || !map?.isSourceLoaded('waypoints')) return;
      try {
        let data = (await source.getData()) as FeatureCollection<Point, WaypointProperties>;
        if (active) available = data.features;
      } catch {
        if (active) loadError = true;
      }
    }
    map?.on('sourcedata', load);
    map?.on('styledata', load);
    void load();
    return () => {
      active = false;
      map?.off('sourcedata', load);
      map?.off('styledata', load);
    };
  });
  const matches = $derived(
    available
      .filter((point) =>
        point.properties.name.toLocaleLowerCase().includes(query.toLocaleLowerCase()),
      )
      .slice(0, 30),
  );
  function retryLoad() {
    let source = mapState.map?.getSource<GeoJSONSource>('waypoints');
    let data = source?.serialize().data;
    if (source && data) void source.setData(data);
    retryCount++;
  }
  async function change(command: TaskCommand) {
    busy = true;
    error = false;
    try {
      notSaved = !(await client.changeTask(command));
    } catch {
      error = true;
    } finally {
      busy = false;
    }
  }
  function utcTime({ unixMilliseconds }: TaskTime) {
    return new Date(unixMilliseconds).toLocaleTimeString(getLocale(), { timeZone: 'UTC' });
  }
  async function stop() {
    await change({ type: 'stop' });
    if (!error) confirmingStop = false;
  }
  async function save() {
    busy = true;
    try {
      notSaved = !(await client.saveTask());
    } catch {
      notSaved = true;
    } finally {
      busy = false;
    }
  }
</script>

<ScreenScaffold
  title={replay.current ? m.replay_task_heading() : m.task_heading()}
  backHref={resolve('/navigation')}
  backLabel={m.navigation_heading()}
>
  {#if replay.current}<ReplayTaskNotice />{/if}
  {#if task.progress.start}<p>{m.task_start()}: {utcTime(task.progress.start)} UTC</p>{/if}
  {#if task.progress.finish}<p>{m.task_finish()}: {utcTime(task.progress.finish)} UTC</p>{/if}
  <ol>
    {#each task.points as point, index (point.id)}
      <li aria-current={point.id === task.target ? 'step' : undefined}>
        <span>
          {index === 0
            ? m.task_start()
            : index === task.points.length - 1
              ? m.task_finish()
              : m.task_turnpoint()} · 500 m
        </span>
        <div class="point">
          <Button
            variant="secondary"
            onclick={() => change({ type: 'select', id: point.id })}
            disabled={busy || task.points.length < 2}
          >
            {navigationLabel({ target: point.target, traffic: null })}
          </Button>
          <Button
            aria-label={m.task_up()}
            disabled={busy || index === 0}
            onclick={() => change({ type: 'move', id: point.id, index: index - 1 })}
          >
            ↑
          </Button>
          <Button
            aria-label={m.task_down()}
            disabled={busy || index === task.points.length - 1}
            onclick={() => change({ type: 'move', id: point.id, index: index + 1 })}
          >
            ↓
          </Button>
          <Button
            aria-label={m.task_remove()}
            disabled={busy}
            onclick={() => change({ type: 'remove', id: point.id })}
          >
            ×
          </Button>
        </div>
      </li>
    {/each}
  </ol>
  <h2>{m.task_add()}</h2>
  <label>{m.task_search()}<input type="search" bind:value={query} /></label>
  {#if loadError}<p role="alert">{m.waypoint_load_failed()}</p>
    <Button onclick={retryLoad}>{m.retry()}</Button>{/if}
  {#each matches as waypoint (waypoint.properties.id)}
    <Button
      variant="secondary"
      disabled={busy}
      onclick={() => change({ type: 'add', target: waypointTarget(waypoint) })}
    >
      {waypoint.properties.name}
    </Button>
  {/each}
  {#if error || notSaved || navigation.taskSaveFailed}<p role="alert">{m.task_failed()}</p>{/if}
  {#if notSaved || navigation.taskSaveFailed}<Button onclick={save} loading={busy}>
      {m.retry()}
    </Button>{/if}
  {#snippet actions()}
    {#if task.points.length >= 2}<NavigateButton target={{ type: 'task' }} />{/if}
    {#if task.points.length}<PinTargetButton target={{ type: 'task' }} />{/if}
    {#if task.points.length}<Button
        variant="destructive-outline"
        onclick={() => (confirmingStop = true)}
        disabled={busy}
      >
        {m.task_stop()}
      </Button>{/if}
  {/snippet}
</ScreenScaffold>

<ConfirmDialog
  bind:open={confirmingStop}
  title={m.task_stop_confirm_title()}
  description={m.task_stop_hint()}
  cancelLabel={m.cancel()}
  confirmLabel={m.task_stop()}
  pending={busy}
  error={error ? m.task_failed() : undefined}
  onCancel={() => (confirmingStop = false)}
  onConfirm={() => void stop()}
/>

<style>
  li {
    margin-block: var(--space-3);
  }
  li[aria-current] {
    border-left: 3px solid currentColor;
    padding-left: var(--space-2);
  }
  .point {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  input {
    display: block;
    width: 100%;
  }
</style>
