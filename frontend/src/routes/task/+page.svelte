<!-- The task editor. Its sheet shows above the map, and the map shows the complete task. -->
<script lang="ts">
  import type { FeatureCollection, Point, Position } from 'geojson';
  import type { GeoJSONSource, Map as MapLibreMap, MapMouseEvent } from 'maplibre-gl';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
  import type { TaskId } from '#lib/protocol/generated/TaskId.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { WaypointFeature, WaypointProperties } from '#lib/waypoints.js';
  import type { Drop } from './map-drag.svelte';
  import type { SnapProblem } from './snap';
  import type { ListedTask, RemovedTask } from './task-list';

  import { tick, untrack } from 'svelte';
  import { afterNavigate } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { closeOnBack } from '#lib/close-on-back.svelte.js';
  import { closeControlSheet, recordMapOrigin } from '#lib/control-sheet-history.js';
  import { closestLongitude } from '#lib/geographic-position.js';
  import { mapPadding } from '#lib/map-padding.js';
  import { positionCoordinates } from '#lib/map/ownship.js';
  import { pointGroups } from '#lib/map/task-labels.js';
  import { routeCoordinates } from '#lib/map/task-route.js';
  import { zoneReach } from '#lib/map/task-zones.js';
  import { waypointTarget } from '#lib/navigation-target.js';
  import { m } from '#lib/paraglide/messages.js';
  import { pointSymbol } from '#lib/task/points.js';
  import { zoneOf } from '#lib/task/zones.js';
  import { MIN_WAYPOINT_ZOOM } from '#lib/waypoints.js';
  import { AddMode } from './add-mode.svelte';
  import { needsOtherZoom, releaseCamera, showRoute, showZone } from './camera';
  import DragBar from './DragBar.svelte';
  import { InsertionPreview } from './insertion-preview.svelte';
  import { MapDrag } from './map-drag.svelte';
  import { findEditTarget, findTapTarget } from './map-tap';
  import MapButtons from './MapButtons.svelte';
  import PointSheet from './PointSheet.svelte';
  import PreviewSheet from './PreviewSheet.svelte';
  import RulesSheet from './RulesSheet.svelte';
  import { snapPoint } from './snap';
  import { listedTasks } from './task-list';
  import TaskDetailsSheet from './TaskDetailsSheet.svelte';
  import TaskListSheet from './TaskListSheet.svelte';
  import TaskSheet from './TaskSheet.svelte';
  import WaypointSearchSheet from './WaypointSearchSheet.svelte';
  import ZoneSheet from './ZoneSheet.svelte';

  const app = getAppContext();
  const { client, instruments, navigation, mapState, replay, settings, taskEditor, waypoints } =
    app;
  const task = $derived(navigation.task);
  /** Changes only when another task opens. An effect that reads `task.id` runs after each edit. */
  const taskId = $derived(task.id);
  const replaying = $derived(replay.current !== null);
  const points = $derived(taskEditor.points);
  const onSave = $derived(navigation.taskSaveFailed ? save : undefined);
  let saving = $state(false);
  /** The waypoints of the map, or `null` until they are loaded. */
  let loadedWaypoints = $state.raw<WaypointFeature[] | null>(null);
  let loadError = $state(false);
  let retryCount = $state(0);
  const available = $derived.by(() => {
    if (loadError) return 'failed';
    let hasSource = waypoints.current.sources.some(({ type }) => type === 'active');
    return loadedWaypoints ?? (hasSource ? 'loading' : []);
  });

  /** The ID of the point whose details are open. */
  let selectedId = $state<number | null>(null);
  const selected = $derived(points.find(({ id }) => id === selectedId));
  const selectedIndex = $derived(points.findIndex(({ id }) => id === selectedId));

  /**
   * The page that replaces the list or the details, or `null` without one. The page for the zone belongs
   * to the selected point, and `taskDetails` to `detailedTask`.
   */
  let sheetPage = $state<'tasks' | 'taskDetails' | 'search' | 'rules' | 'zone' | null>(null);
  let pageSize = $state<SheetSize>('full');
  /** The scroll position of the list of tasks, which must not change while the page of a task is open. */
  let tasksScrollTop = $state(0);
  let tasksHeaderHeight = $state(0);
  let detailedTaskId = $state<TaskId | null>(null);
  const detailedTask = $derived.by(() => {
    let tasks = listedTasks(task, taskEditor, navigation.otherTasks);
    return tasks.find(({ id }) => id === detailedTaskId);
  });

  /** Whether the list of tasks has another row than the open task. A replay has no such list. */
  const hasOtherRows = $derived(
    navigation.otherTasks.length > 0 || (!replaying && taskEditor.taskAtTakeoff !== null),
  );

  /** The tasks that the pilot removed since the list of tasks opened. The list has a button to undo this. */
  let removedTasks = $state.raw<RemovedTask[]>([]);

  /** The preview of a new point. It starts with a waypoint that the pilot tapped. */
  const insertion = new InsertionPreview(taskEditor, () => task.zones);
  const previewed = $derived(insertion.current);
  const previewing = $derived(previewed !== null);

  const addMode = new AddMode({ taskEditor, onStart: startAddMode, onEnd: endAddMode });
  /** The size of the list and of the details. */
  let size = $state<SheetSize>(addMode.active ? 'peek' : 'half');
  /** The size from before the add mode or the preview. */
  let previousSize: SheetSize = 'half';
  /** The scroll position of the list, which must not change while the details of a point are open. */
  let listScrollTop = $state(0);
  let listHeaderHeight = $state(0);
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. It is
   * `null` until the sheet has its place, and does not change while the sheet covers the map.
   */
  let covered = $state.raw<{ bottom: number; left: number } | null>(null);
  /** Whether the sheet leaves only a strip of the map, as the full sheet in portrait does. */
  let mapCovered = $state(false);
  /** Whether the pilot moved the map after it showed the complete task. */
  let moved = $state(false);
  /**
   * Whether a tap in the add mode hit a waypoint or a point, or a drag in this mode moved a point. It is
   * also set during a preview. A change of the points then does not move the camera, because the next tap
   * would hit another place.
   */
  let tapped = $state(false);
  /**
   * The reach of the zone that the map shows instead of the complete task, in meters, or `null` while the
   * page for the zone is closed. It does not follow each change of the zone, because a zone that always
   * has the same size on the screen would hide the change.
   */
  let shownReach = $state<number | null>(null);
  /** The zoom from before the editor. */
  let previousZoom = 0;
  let mapButtons = $state<MapButtons>();
  const shownWaypoints = $derived(typeof available === 'string' ? [] : available);
  /** Whether the legs have dots that insert a point. In the add mode, new points go to the end. */
  const showsDots = $derived(!addMode.active && !sheetPage && !previewing);
  const mapDrag = new MapDrag({
    taskEditor,
    insertion,
    // A drag must not change the point that the search replaces. The pages for the rules and for a zone
    // show the zones without the dots.
    covered: () => (sheetPage || mapCovered ? null : covered),
    selectedId: () => selectedId,
    dots: () => showsDots,
    waypoints: () => shownWaypoints,
    onPan: () => (moved = true),
    onDrop: finishDrag,
  });
  /** The height of a hint with two lines, the space below it, and the ring of a point, in CSS pixels. */
  const HINT_SPACE = 104;
  /** Whether the hint would cover the new point of the preview. */
  const hintCoversPoint = $derived.by(() => {
    let { map, center, zoom, bearing } = mapState;
    if (!previewed || !covered || !map) return false;
    // The position on the screen depends on the camera.
    void [center, zoom, bearing];
    let [longitude, latitude] = routeCoordinates(points)[previewed.index];
    // On a rotated map, another copy of the world has another `y`.
    let { y } = map.project([closestLongitude(longitude, center.lng), latitude]);
    return y > map.getCanvas().clientHeight - covered.bottom - HINT_SPACE;
  });
  const hint = $derived.by(() => {
    if (previewing) return hintCoversPoint ? undefined : m.task_hint_preview();
    if (!addMode.active) return undefined;
    if (points.length === 0) return m.task_hint_start();
    if (points.length === 1) return m.task_hint_next();
    let [circle] = pointGroups(points, mapState.zoom);
    let symbol = circle.map((index) => pointSymbol(index, points.length)).join('/');
    // A tap on a circle that also has the last point ends the mode.
    let isEnd = circle.includes(points.length - 1);
    return isEnd ? m.task_hint_end({ symbol }) : m.task_hint_close({ symbol });
  });
  /** Changes when the first position arrives, but not when the glider moves. */
  const showsGlider = $derived(points.length === 0 && instruments.current.gps !== null);
  /** The core also publishes the task without a change of the route, such as after a seek. */
  const routeKey = $derived(JSON.stringify(routeCoordinates(points)));

  afterNavigate(recordMapOrigin);

  closeOnBack(
    // An undo can bring back the second point while a page is open. Back must close the page first.
    () => addMode.active && points.length >= 2 && !selected && !sheetPage,
    () => addMode.toggle(),
  );
  closeOnBack(() => selected !== undefined, closeDetails);
  closeOnBack(() => sheetPage !== null, closePage);
  closeOnBack(() => sheetPage === 'taskDetails', showTasks);
  closeOnBack(() => previewing, insertion.cancel);
  closeOnBack(() => mapDrag.active, mapDrag.cancel);
  $effect(() => {
    // A redo brings the point back, and a new point can get the ID of a point that the core
    // rejected or that a replay had.
    if (selectedId === null || selected) return;
    closePage();
    closeDetails();
    lockTapPlace();
  });

  /** The time after `lockTapPlace()` for which the place of the last tap is locked, in milliseconds. */
  const TAP_LOCK_MS = 600;
  /** The largest distance between the two taps of a double tap, in CSS pixels. */
  const DOUBLE_TAP_DISTANCE = 32;
  let lockedUntil = 0;
  let lastTap = { x: 0, y: 0, time: 0 };

  /**
   * Ignores other taps at the place of the last one, until a tap at another place. Call this when the
   * last tap can move another button below the finger, because a double tap would hit it.
   */
  function lockTapPlace() {
    lockedUntil = performance.now() + TAP_LOCK_MS;
  }

  function dropLockedTap(event: MouseEvent) {
    // A tap before the other task opens belongs to neither of them.
    if (mapDrag.isEndOfDrag(event) || taskEditor.switching) {
      event.stopPropagation();
      return;
    }
    let { clientX: x, clientY: y } = event;
    let distance = Math.hypot(x - lastTap.x, y - lastTap.y);
    // The browser creates a `dblclick` event after the second `click` event, with a later time.
    let time = event.type === 'dblclick' ? lastTap.time : event.timeStamp;
    lastTap = { x, y, time };
    if (distance >= DOUBLE_TAP_DISTANCE) lockedUntil = 0;
    if (time >= lockedUntil) return;
    event.stopPropagation();
    // The browser changes a radio button also without a handler for the tap.
    event.preventDefault();
    continueCamera();
  }

  $effect(() => {
    let map = mapState.map;
    void waypoints.current.generation;
    void retryCount;
    let active = true;
    loadedWaypoints = null;
    loadError = mapState.waypointSourceStatus === 'failed';
    async function load() {
      let source = map?.getSource<GeoJSONSource>('waypoints');
      if (!source || !map?.isSourceLoaded('waypoints')) return;
      try {
        let data = (await source.getData()) as FeatureCollection<Point, WaypointProperties>;
        if (active) loadedWaypoints = data.features;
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

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    previousZoom = map.getZoom();
    return untrack(() => releaseCamera(map, mapState));
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    // Only a camera move by the user has an `originalEvent`, except for a single wheel step.
    let move = (event: { type: string; originalEvent?: unknown }) => {
      if (event.originalEvent || event.type === 'wheel') moved = true;
    };
    let resize = () => {
      if (!keepsView()) updateCamera(map);
    };
    map.on('move', move);
    map.on('wheel', move);
    map.on('resize', resize);
    return () => {
      map.off('move', move);
      map.off('wheel', move);
      map.off('resize', resize);
    };
  });

  /** Whether the sheet is low because of a preview. */
  let lowered = false;
  // The sheet of the preview must have its size before it shows. The add mode can start with the end of
  // the preview, so this must run before `addMode.follow()`.
  $effect.pre(() => {
    if (previewing && !lowered) untrack(startPreview);
    // The drag of another point ends the preview too. A higher sheet would cover the map below the finger.
    else if (!previewing && lowered && !mapDrag.active) untrack(endPreview);
  });
  // All pages show the points of the editor.
  $effect(() => insertion.cancel);
  $effect(() => {
    void [taskEditor.lastChange, points.length];
    untrack(() => addMode.follow());
  });
  const changeFailed = $derived(taskEditor.failed || navigation.taskSaveFailed);
  let failureShown = false;
  $effect(() => {
    if (!changeFailed) failureShown = false;
    // During a drag, a higher sheet would cover the map below the finger. The sheet of a preview does not
    // show the errors.
    if (!changeFailed || failureShown || mapDrag.active || previewing) return;
    failureShown = true;
    untrack(showErrors);
  });
  $effect(() => {
    // The mode belongs to one task. Normal mode and each replay have their own one.
    void [app.modeNumber, taskId];
    untrack(() => addMode.reset());
  });
  let shownTaskId = untrack(() => taskId);
  $effect(() => {
    if (taskId === shownTaskId) return;
    let previousId = shownTaskId;
    shownTaskId = taskId;
    untrack(() => showOpenedTask(previousId));
  });

  $effect(() => {
    let map = mapState.map;
    if (!map || !(addMode.active || previewing)) return;
    // Two fast taps add two points. In a preview, the second tap would hit the changed task.
    map.doubleClickZoom.disable();
    return () => map.doubleClickZoom.enable();
  });

  $effect(() => {
    let map = mapState.map;
    if (map) return mapDrag.attach(map);
  });
  $effect(() => {
    mapState.markedPointId = mapDrag.current?.id ?? previewed?.id ?? null;
    return () => (mapState.markedPointId = null);
  });
  $effect(() => {
    mapState.selectedPointId = selectedId;
    return () => (mapState.selectedPointId = null);
  });
  $effect(() => {
    mapState.previewedPointId = previewed?.id ?? null;
    return () => (mapState.previewedPointId = null);
  });
  $effect(() => {
    mapState.showLegDots = showsDots && !mapDrag.active;
    return () => (mapState.showLegDots = false);
  });

  $effect(() => {
    let map = mapState.map;
    map?.on('click', tapMap);
    return () => void map?.off('click', tapMap);
  });

  let previousLeft: number | undefined;
  $effect(() => {
    let map = mapState.map;
    void [covered, mapCovered];
    // A rotation changes the left edge.
    let keeps = untrack(keepsView) && covered?.left === previousLeft;
    previousLeft = covered?.left;
    if (map && !keeps) untrack(() => updateCamera(map));
  });
  $effect(() => {
    let reach =
      sheetPage === 'zone' && selected
        ? zoneReach(zoneOf(selected, selectedIndex, points.length, task.zones))
        : null;
    let shown = untrack(() => shownReach);
    if (reach === null || shown === null || needsOtherZoom(reach, shown)) shownReach = reach;
  });
  $effect(() => {
    let map = mapState.map;
    void [routeKey, showsGlider, shownReach];
    if (map && !moved && !tapped && !mapDrag.active) untrack(() => updateCamera(map));
  });

  /**
   * Whether the map stays in place during a preview, also when the sheet or the on-screen keyboard
   * leaves more space. The lowest sheet hides nothing that the pilot saw before.
   */
  function keepsView(): boolean {
    return previewing && size === 'peek';
  }

  /** Moves the camera to its place again after a tap, because each touch stops its animation. */
  function continueCamera() {
    if (mapState.map && !moved && !tapped) updateCamera(mapState.map);
  }

  /**
   * Shows the complete task beside the sheet, or the zone while its page is open. After the pilot moved
   * the map, only the padding changes. While the sheet covers the map, this does nothing, because
   * `covered` can then be higher than the map above the on-screen keyboard. During a drag, the map must
   * stay below the finger.
   */
  function updateCamera(map: MapLibreMap) {
    if (!covered || mapCovered || mapDrag.active) return;
    let padding = mapPadding(map, covered);
    if (moved) {
      // The middle of the area stays in the middle, also after a rotation of the device.
      map.easeTo({ padding });
      return;
    }
    if (shownReach !== null && selected) {
      showZone(map, routeCoordinates(points)[selectedIndex], { reach: shownReach, padding });
      return;
    }
    let position = instruments.current.gps?.position;
    let ownship = position ? positionCoordinates(position) : null;
    showRoute(map, routeCoordinates(points), { ownship, zoom: previousZoom, padding });
  }

  function showAll() {
    moved = false;
    tapped = false;
  }

  function setCoveredArea(area: { bottom: number; left: number }) {
    mapCovered = (sheetPage ? pageSize : size) === 'full' && area.left === 0;
    // Another page of the sheet can cover the same area. The camera must then not move.
    if (area.bottom === covered?.bottom && area.left === covered.left) return;
    if (!mapCovered) covered = area;
  }

  /** Raises the lowest sheet, because it hides the errors and the buttons to try again. */
  function showErrors() {
    let isPageLow = sheetPage !== null && pageSize === 'peek';
    if (size !== 'peek' && !isPageLow) return;
    if (size === 'peek') size = 'half';
    if (isPageLow) pageSize = 'half';
    lockTapPlace();
  }

  function startAddMode() {
    // Without its point, the search for another waypoint would add a new point.
    if (selectedId !== null) closePage();
    closeDetails();
    previousSize = size;
    size = 'peek';
    lockTapPlace();
  }

  /** Restores the size from before the add mode or the preview, unless the pilot changed it. */
  function restoreSize() {
    if (size === 'peek') size = previousSize;
  }

  function endAddMode() {
    restoreSize();
    tapped = false;
    lockTapPlace();
  }

  function startPreview() {
    lowered = true;
    previousSize = size;
    size = 'peek';
  }

  function endPreview() {
    lowered = false;
    restoreSize();
    tapped = false;
    // The list can now be below the finger.
    lockTapPlace();
  }

  /** Shows a waypoint in the nearest leg, or adds the second point of a task without a leg. */
  function previewWaypoint(waypoint: WaypointFeature) {
    let target = waypointTarget(waypoint);
    if (points.length < 2) taskEditor.add(target);
    else {
      tapped = true;
      insertion.show(target);
    }
    // The second tap of a double tap would zoom the map.
    lockTapPlace();
  }

  /** Inserts the waypoint below the dot of a leg. */
  function insertAtDot({ leg, position }: { leg: number; position: Position }, zoom: number) {
    let [previous, next] = points.slice(leg).map(({ target }) => target);
    let options = { waypoints: shownWaypoints, others: [], held: null, previous, next };
    let snap = snapPoint(position, zoom, options);
    if ('target' in snap) taskEditor.insert(snap.target, leg + 1);
    else explainProblem(snap.problem, { atDot: true });
    // The second tap of a double tap would hit the new point or zoom the map.
    lockTapPlace();
  }

  function tapMap({ lngLat, originalEvent, target: map }: MapMouseEvent) {
    let position = lngLat.toArray();
    let zoom = map.getZoom();
    if (!addMode.active) {
      let options = { dots: showsDots, markedId: previewed?.id ?? null };
      let target = findEditTarget(position, zoom, points, shownWaypoints, options);
      if (sheetPage) closePage();
      if (target && 'indexes' in target)
        openNextDetails(target.indexes.map((index) => points[index].id));
      else closeDetails();
      if (target && 'waypoint' in target) previewWaypoint(target.waypoint);
      else if (target && 'leg' in target) insertAtDot(target, zoom);
      else if (!target) insertion.cancel();
      continueCamera();
      return;
    }
    let target = findTapTarget(position, zoom, points, shownWaypoints);
    if (sheetPage) closePage();
    // The sheet must show the task that grows.
    closeDetails();
    if (target) {
      tapped = true;
      addMode.tap(target, originalEvent.timeStamp);
    } else {
      explainProblem('noWaypoint');
      continueCamera();
    }
  }

  /** Tells why a place on the map has no waypoint. */
  const missingWaypointText = $derived.by(() => {
    if (available === 'loading') return m.waypoint_loading();
    if (available === 'failed') return m.waypoint_load_failed();
    if (available.length === 0) return m.task_search_no_waypoints();
    return mapState.zoom < MIN_WAYPOINT_ZOOM ? m.task_zoom_in() : m.task_no_waypoint_here();
  });

  function snapProblemText(problem: SnapProblem): string {
    if (problem === 'noWaypoint') return missingWaypointText;
    return problem === 'previousPoint' ? m.task_previous_is_here() : m.task_next_is_here();
  }

  /** Tells why a tap or a drop on the map had no effect. */
  function explainProblem(problem: SnapProblem, { atDot = false } = {}) {
    // The sheet of a preview does not show the errors.
    if (problem === 'noWaypoint' && available === 'failed' && !previewing) showErrors();
    let text = snapProblemText(problem);
    if (atDot && text === m.task_no_waypoint_here()) text = m.task_no_waypoint_at_dot();
    mapButtons?.showMessage(text);
  }

  function finishDrag({ id, changed, problem }: Drop) {
    if (problem) explainProblem(problem);
    if (!changed) return;
    if (addMode.active || previewing) tapped = true;
    // The sheet must not show the details of another point than the one that changed.
    if (id !== selectedId) closeDetails();
  }

  /**
   * Opens the details of the point after the selected one, or of the first of these points. The new
   * point of a preview has no details.
   */
  function openNextDetails(ids: number[]) {
    if (previewed && ids.includes(previewed.id)) return;
    insertion.cancel();
    selectedId = ids[(ids.findIndex((id) => id === selectedId) + 1) % ids.length];
    if (size !== 'peek') return;
    size = 'half';
    // The sheet can now be below the finger.
    lockTapPlace();
  }

  function closeDetails() {
    selectedId = null;
  }

  function openTasks() {
    pageSize = 'full';
    tasksScrollTop = 0;
    removedTasks = [];
    showTasks();
  }

  function showTasks() {
    sheetPage = 'tasks';
    lockTapPlace();
  }

  function openTaskDetails(id: TaskId) {
    detailedTaskId = id;
    sheetPage = 'taskDetails';
    lockTapPlace();
  }

  /** Removes the task of the open page and returns to the list, which has the undo button. */
  function removeTask(task: ListedTask) {
    let { id } = task;
    let earlier = removedTasks.filter((removed) => removed.task.id !== id);
    removedTasks = [...earlier, { task, wasOpen: id === taskId }];
    taskEditor.removeTask(id);
    showTasks();
  }

  function undoTaskRemoval(id: TaskId) {
    taskEditor.undoTaskRemoval(id);
    // The second tap of a double tap would open a task.
    lockTapPlace();
  }

  /** Opens a task from the list. The list closes when the core has published the task. */
  function openTask(id: TaskId) {
    if (id === taskId) closePage();
    else taskEditor.openTask(id);
  }

  function openNewTask() {
    // The list also has the button while an empty task is open. A task that lost its points has its old name.
    if (points.length === 0 && !task.name) closePage();
    else taskEditor.openNewTask();
  }

  /**
   * Shows the points of a task that just opened, and the complete task on the map. After the removal of the
   * open task, the list stays open for the undo.
   */
  function showOpenedTask(previousId: TaskId) {
    // Another task can have points with the same IDs.
    mapDrag.cancel();
    insertion.cancel();
    closeDetails();
    let wasRemoved = removedTasks.some((removed) => removed.task.id === previousId);
    if (sheetPage && !wasRemoved) closePage();
    listScrollTop = 0;
    showAll();
    if (!addMode.active) return;
    // The mode does not start again when it was active in the earlier task.
    size = 'peek';
    lockTapPlace();
  }

  /** Opens the search for the selected point, or for a new point without a selected one. */
  function openSearch() {
    sheetPage = 'search';
    pageSize = 'full';
    lockTapPlace();
  }

  function openRules() {
    sheetPage = 'rules';
    // The map shows how the rules change the zones.
    pageSize = 'half';
    lockTapPlace();
  }

  function openZone() {
    sheetPage = 'zone';
    // The map shows each change of the zone.
    pageSize = 'half';
    // The map moves to the zone, and to the complete task after the page closes.
    showAll();
    lockTapPlace();
  }

  /** Makes space for a field above the on-screen keyboard. A lower page does not scroll. */
  function raisePage() {
    if (pageSize === 'full') return;
    pageSize = 'full';
    // Another button can now be below the finger. The field gets the focus before the `click` event of the
    // tap, which would end the lock.
    setTimeout(lockTapPlace);
  }

  function resetZone() {
    if (selected) taskEditor.setZone(selected, undefined);
    // The button goes away, and the second tap of a double tap would change a value of the other zone.
    lockTapPlace();
  }

  function closePage() {
    sheetPage = null;
    lockTapPlace();
  }

  function pick(target: NavigationTarget) {
    if (selected) taskEditor.replace(selected, target);
    else taskEditor.add(target);
    // The new point can be outside of the visible part of the map.
    tapped = false;
    closePage();
  }

  function toggleClosed() {
    if (taskEditor.closed) taskEditor.open();
    else addMode.close();
    // The second tap of a double tap would take the change back.
    lockTapPlace();
  }

  /** Closes all pages of the sheet and the editor. */
  async function closeEditor() {
    closePage();
    closeDetails();
    // `closeControlSheet()` can go back in the history. An open page would stop this navigation.
    await tick();
    await closeControlSheet();
  }

  function retryLoad() {
    let source = mapState.map?.getSource<GeoJSONSource>('waypoints');
    let data = source?.serialize().data;
    if (source && data) void source.setData(data);
    retryCount++;
  }
  async function save() {
    saving = true;
    try {
      await client.saveTask();
    } catch (error) {
      console.warn('Could not save the task', error);
    } finally {
      saving = false;
    }
  }
</script>

<!-- The map zooms with a `dblclick` event. -->
<svelte:window onclickcapture={dropLockedTap} ondblclickcapture={dropLockedTap} />

{#if covered}
  <MapButtons
    bind:this={mapButtons}
    {covered}
    hidden={mapCovered || mapDrag.active}
    {taskEditor}
    showsHistory={sheetPage !== 'tasks' && sheetPage !== 'taskDetails'}
    {previewing}
    {hint}
    onShowAll={moved && points.length > 0 && sheetPage !== 'zone' ? showAll : undefined}
  />
{/if}

{#if covered && mapDrag.current}
  {let { id, y, problem } = $derived(mapDrag.current)}
  <DragBar
    {points}
    ruleSet={taskEditor.rules.ruleSet}
    zones={task.zones}
    {id}
    {y}
    problem={problem && snapProblemText(problem)}
    waypoints={shownWaypoints}
    {covered}
    distanceUnit={settings.current.units.distance}
  />
{/if}

{#if sheetPage === 'tasks'}
  <TaskListSheet
    {task}
    {taskEditor}
    otherTasks={navigation.otherTasks}
    {removedTasks}
    distanceUnit={settings.current.units.distance}
    now={Date.now()}
    {onSave}
    {saving}
    bind:size={pageSize}
    bind:scrollTop={tasksScrollTop}
    bind:expandedHeaderHeight={tasksHeaderHeight}
    onCoveredArea={setCoveredArea}
    onOpen={openTask}
    onEdit={openTaskDetails}
    onUndoRemoval={undoTaskRemoval}
    onTakeoff={() => taskEditor.copyTaskAtTakeoff()}
    onNew={openNewTask}
    onBack={closePage}
    onClose={closeEditor}
  />
{:else if sheetPage === 'taskDetails' && detailedTask}
  {let { id } = $derived(detailedTask)}
  <TaskDetailsSheet
    task={detailedTask}
    active={id === taskId}
    distanceUnit={settings.current.units.distance}
    now={Date.now()}
    rejected={taskEditor.failed}
    {onSave}
    {saving}
    bind:size={pageSize}
    onCoveredArea={setCoveredArea}
    onFocus={raisePage}
    onRename={(name) => taskEditor.rename(id, name)}
    onCopy={() => taskEditor.copyTask(id)}
    onRemove={removeTask}
    onBack={showTasks}
    onClose={closeEditor}
  />
{:else if sheetPage === 'search'}
  <WaypointSearchSheet
    {taskEditor}
    replaced={selected}
    waypoints={available}
    onRetry={retryLoad}
    glider={instruments.current.gps?.position ?? null}
    distanceUnit={settings.current.units.distance}
    bind:size={pageSize}
    onCoveredArea={setCoveredArea}
    onPick={pick}
    onBack={closePage}
    onClose={closeEditor}
  />
{:else if sheetPage === 'rules'}
  <RulesSheet
    {taskEditor}
    altitudeUnit={settings.current.units.altitude}
    speedUnit={settings.current.units.speed}
    {onSave}
    {saving}
    bind:size={pageSize}
    showsHistory={mapCovered}
    onCoveredArea={setCoveredArea}
    onBack={closePage}
    onClose={closeEditor}
  />
{:else if sheetPage === 'zone' && selected}
  <ZoneSheet
    id={selected.id}
    zones={task.zones}
    {taskEditor}
    {onSave}
    {saving}
    bind:size={pageSize}
    showsHistory={mapCovered}
    onCoveredArea={setCoveredArea}
    onFocus={raisePage}
    onReset={resetZone}
    onBack={closePage}
    onClose={closeEditor}
  />
{:else if selected}
  <PointSheet
    point={selected}
    {task}
    {taskEditor}
    waypoints={shownWaypoints}
    distanceUnit={settings.current.units.distance}
    isTaskTarget={navigation.current?.target.type === 'task'}
    {onSave}
    {saving}
    bind:size
    showsHistory={mapCovered}
    onCoveredArea={setCoveredArea}
    onZone={openZone}
    onReplace={openSearch}
    onBack={closeDetails}
    onClose={closeEditor}
  />
{:else if previewed}
  <PreviewSheet
    point={previewed}
    {task}
    {taskEditor}
    waypoints={shownWaypoints}
    distanceUnit={settings.current.units.distance}
    bind:size
    onCoveredArea={setCoveredArea}
    onOtherLeg={() => insertion.showOtherLeg()}
    onInsert={() => insertion.insert()}
    onCancel={insertion.cancel}
    onSelect={(id) => openNextDetails([id])}
  />
{:else}
  <TaskSheet
    {task}
    {taskEditor}
    waypoints={shownWaypoints}
    distanceUnit={settings.current.units.distance}
    {replaying}
    {onSave}
    {saving}
    onRetryWaypoints={available === 'failed' ? retryLoad : undefined}
    bind:size
    showsHistory={mapCovered}
    bind:scrollTop={listScrollTop}
    bind:expandedHeaderHeight={listHeaderHeight}
    onCoveredArea={setCoveredArea}
    onAdd={openSearch}
    onTasks={openTasks}
    onRules={openRules}
    onSelect={(id) => (selectedId = id)}
    onNew={openNewTask}
    onClose={closeControlSheet}
  >
    {#snippet actions()}
      <div class={['actions', { single: points.length === 0 && !hasOtherRows }]}>
        {#if points.length === 0}
          {#if hasOtherRows}
            <Button variant="secondary" onclick={openTasks}>
              <span class="i-mdi-folder-outline" aria-hidden="true"></span>
              {m.task_list()}
            </Button>
          {/if}
        {:else}
          <Button
            variant={addMode.active ? 'primary' : 'secondary'}
            onclick={() => addMode.toggle()}
          >
            {#if addMode.active}
              <span class="i-mdi-check" aria-hidden="true"></span>
              {m.task_add_done()}
            {:else}
              <span class="i-mdi-map-marker-plus" aria-hidden="true"></span>
              {m.task_add_points()}
            {/if}
          </Button>
        {/if}
        {#if points.length < 2}
          <Button variant="secondary" onclick={openSearch}>
            <span class="i-mdi-magnify" aria-hidden="true"></span>
            {m.task_add_by_name()}
          </Button>
        {:else}
          <Button variant="secondary" aria-pressed={taskEditor.closed} onclick={toggleClosed}>
            {#if taskEditor.closed}
              <span class="i-mdi-check-circle closed" aria-hidden="true"></span>
              {m.task_closed()}
            {:else}
              <span class="i-mdi-vector-polygon" aria-hidden="true"></span>
              {m.task_close()}
            {/if}
          </Button>
        {/if}
      </div>
    {/snippet}
  </TaskSheet>
{/if}

<style>
  .actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
  }

  .actions.single {
    grid-template-columns: 1fr;
  }

  .actions span {
    flex-shrink: 0;
    font-size: 1.5rem;
  }

  .closed {
    color: var(--color-success-text);
  }
</style>
