<script lang="ts">
  import { afterNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet, recordMapOrigin } from '#lib/control-sheet-history.js';
  import { openAreaFromPanel } from '#lib/map-inspector-history.js';
  import { getControlSheet } from '../control-sheet';
  import TaskPanel from './TaskPanel.svelte';

  const { client, instruments, navigation, replay, settings } = getAppContext();
  const { setCoveredArea } = getControlSheet();
  const task = $derived(navigation.task);

  afterNavigate(recordMapOrigin);

  /** The editor replaces the panel, so that one Back returns to the map. */
  function edit() {
    void goto(resolve('/task'), { replace: true, state: page.state });
  }
</script>

<TaskPanel
  {task}
  values={navigation.taskValues}
  distanceUnit={settings.current.units.distance}
  altitudeUnit={settings.current.units.altitude}
  speedUnit={settings.current.units.speed}
  altitude={instruments.current.derived?.altitude ?? null}
  gps={instruments.current.gps}
  guiding={navigation.current?.target.type === 'task'}
  disabled={replay.current !== null && replay.current.seek !== null}
  onSelect={(id) => client.changeTask(task.id, { type: 'makeNext', id })}
  onFly={() => client.setNavigationTarget({ type: 'task' })}
  onEdit={edit}
  onMoveTarget={openAreaFromPanel}
  onCoveredArea={setCoveredArea}
  onClose={closeControlSheet}
/>
