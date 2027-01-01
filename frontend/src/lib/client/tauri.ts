import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
import type { AircraftConfigurationId } from '#lib/protocol/generated/AircraftConfigurationId.js';
import type { AircraftConfigurationSource } from '#lib/protocol/generated/AircraftConfigurationSource.js';
import type { AircraftId } from '#lib/protocol/generated/AircraftId.js';
import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';
import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';
import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
import type { ChangeSetting } from '#lib/protocol/generated/ChangeSetting.js';
import type { ConnectionSpec } from '#lib/protocol/generated/ConnectionSpec.js';
import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
import type { ExternalDeviceId } from '#lib/protocol/generated/ExternalDeviceId.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { LoadChange } from '#lib/protocol/generated/LoadChange.js';
import type { Locale } from '#lib/protocol/generated/Locale.js';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { NewAircraft } from '#lib/protocol/generated/NewAircraft.js';
import type { PilotChange } from '#lib/protocol/generated/PilotChange.js';
import type { PilotId } from '#lib/protocol/generated/PilotId.js';
import type { PolarPreview } from '#lib/protocol/generated/PolarPreview.js';
import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';
import type { TargetPreview } from '#lib/protocol/generated/TargetPreview.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskName } from '#lib/protocol/generated/TaskName.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrailSample } from '#lib/protocol/generated/TrailSample.js';
import type { Vne } from '#lib/protocol/generated/Vne.js';
import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';
import type { BondedBluetoothDevices } from './bonded-bluetooth-devices';
import type {
  AirspaceDistance,
  ArrivalSubscription,
  ArrivalUpdate,
  AudioMode,
  BasemapStatus,
  BasemapSubscription,
  DebugRecordingFile,
  DebugRecordingStatus,
  DebugRecordingSubscription,
  EnrouteCatalogStatus,
  EnrouteCatalogSubscription,
  EnrouteDownloadStatus,
  EnrouteDownloadSubscription,
  IgcLogStatus,
  IgcLogSubscription,
  LogFile,
  ManagedFileDetails,
  MapViewport,
  NearbyFeatures,
  OgnStatus,
  OgnStatusSubscription,
  PositionInspection,
  ReplayProfile,
  SelectedDataFile,
  StoredFlightTrack,
  StoredIgcLog,
  TerrainStatus,
  TerrainSubscription,
  TopicListener,
  UpdraftClient,
  WeatherLayer,
  WeatherLayerStatus,
  WeatherLayerSubscription,
  WeatherViewport,
  WeglideFlightTrack,
  WeglideGlider,
} from './index';
import type { InternalGpsStatus } from './internal-gps-status';

import { Channel, convertFileSrc, invoke } from '@tauri-apps/api/core';

type ArrivalNotification =
  { type: 'ready'; generation: number; revision: number } | { type: 'failed' };

/** The first message for each mode has the type `state`, and so does the message after a seek. */
type TopicMessage = { type: 'state'; mode: number; topics: Topic[] } | ({ type: 'topic' } & Topic);

/** Invokes the concrete Tauri commands that form the frontend shell boundary. */
export class TauriClient implements UpdraftClient {
  /** The mode that the topics describe, or `null` before the first message. */
  #mode: number | null = null;

  /** Invokes a command for the mode that the pilot sees. It rejects when the mode has ended. */
  #invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
    return invoke(command, { ...args, mode: this.#mode });
  }

  saveTask(): Promise<boolean> {
    return this.#invoke('save_task');
  }
  async changeTask(taskId: TaskId, command: TaskCommand): Promise<boolean> {
    return this.#invoke('change_task', { taskId, command });
  }
  previewTarget(taskId: TaskId, id: number, position: LatLon): Promise<TargetPreview> {
    return this.#invoke('preview_target', { taskId, id, position });
  }
  openTask(taskId: TaskId): Promise<boolean> {
    return this.#invoke('open_task', { taskId });
  }
  openNewTask(): Promise<boolean> {
    return this.#invoke('open_new_task');
  }
  copyTask(taskId: TaskId): Promise<boolean> {
    return this.#invoke('copy_task', { taskId });
  }

  copyTaskAtTakeoff(): Promise<boolean> {
    return this.#invoke('copy_task_at_takeoff');
  }
  removeTask(taskId: TaskId): Promise<boolean> {
    return this.#invoke('remove_task', { taskId });
  }
  undoTaskRemoval(taskId: TaskId): Promise<boolean> {
    return this.#invoke('undo_task_removal', { taskId });
  }
  renameTask(taskId: TaskId, name: TaskName | null): Promise<boolean> {
    return this.#invoke('rename_task', { taskId, name });
  }
  pinTarget(target: NavigationTarget): Promise<boolean> {
    return this.#invoke('pin_target', { target });
  }
  unpinTarget(id: number): Promise<boolean> {
    return this.#invoke('unpin_target', { id });
  }
  setNavigationTarget(target: NavigationTarget | null): Promise<boolean> {
    return this.#invoke('set_navigation_target', { target });
  }

  inspectPosition(position: LatLon): Promise<PositionInspection> {
    return this.#invoke('inspect_position', { ...position });
  }

  nearbyFeatures(position: LatLon, waypointRadiusMeters: number): Promise<NearbyFeatures> {
    return invoke('nearby_features', { ...position, waypointRadiusMeters });
  }

  airspaceDistance(id: string, position: LatLon): Promise<AirspaceDistance | null> {
    return invoke('airspace_distance', { id, ...position });
  }

  subscribeBasemaps(
    onUpdate: (status: BasemapStatus) => void,
    onError: (error: unknown) => void,
  ): BasemapSubscription {
    return subscribeStatus('subscribe_basemaps', 'unsubscribe_basemaps', onUpdate, onError);
  }

  subscribeEnrouteCatalog(
    onUpdate: (status: EnrouteCatalogStatus) => void,
    onError: (error: unknown) => void,
  ): EnrouteCatalogSubscription {
    return subscribeStatus(
      'subscribe_enroute_catalog',
      'unsubscribe_enroute_catalog',
      onUpdate,
      onError,
    );
  }

  subscribeEnrouteDownloads(
    onUpdate: (status: EnrouteDownloadStatus[]) => void,
    onError: (error: unknown) => void,
  ): EnrouteDownloadSubscription {
    return subscribeStatus(
      'subscribe_enroute_downloads',
      'unsubscribe_enroute_downloads',
      onUpdate,
      onError,
    );
  }

  downloadEnrouteFiles(paths: string[]): Promise<void> {
    return invoke('download_enroute_files', { paths });
  }

  cancelEnrouteDownload(path: string): Promise<void> {
    return invoke('cancel_enroute_download', { path });
  }

  getEnrouteBasemapUpdates(): Promise<string[]> {
    return invoke('get_enroute_basemap_updates');
  }

  getEnrouteTerrainUpdates(): Promise<string[]> {
    return invoke('get_enroute_terrain_updates');
  }

  getBasemapFileDetails(sourceName: string): Promise<ManagedFileDetails> {
    return invoke('get_basemap_file_details', { sourceName });
  }

  getTerrainFileDetails(sourceName: string): Promise<ManagedFileDetails> {
    return invoke('get_terrain_file_details', { sourceName });
  }

  refreshEnrouteCatalog(): Promise<void> {
    return invoke('refresh_enroute_catalog');
  }

  subscribeTerrain(
    onUpdate: (status: TerrainStatus) => void,
    onError: (error: unknown) => void,
  ): TerrainSubscription {
    return subscribeStatus('subscribe_terrain', 'unsubscribe_terrain', onUpdate, onError);
  }

  subscribeWeatherLayer(
    layer: WeatherLayer,
    onUpdate: (status: WeatherLayerStatus) => void,
    onError: (error: unknown) => void,
  ): WeatherLayerSubscription {
    return subscribeStatus(
      'subscribe_weather_layer',
      'unsubscribe_weather_layer',
      onUpdate,
      onError,
      { layer },
    );
  }

  setWeatherViewport(layer: WeatherLayer, viewport: WeatherViewport | null): Promise<void> {
    return invoke('set_weather_viewport', { layer, viewport });
  }

  selectWeatherImage(layer: WeatherLayer, unixMilliseconds: number | null): Promise<void> {
    return invoke('select_weather_image', { layer, unixMilliseconds });
  }

  setTrafficViewport(bounds: MapViewport): Promise<void> {
    return this.#invoke('set_traffic_viewport', { bounds });
  }

  subscribeArrivals(
    bounds: MapViewport,
    onUpdate: (update: ArrivalUpdate) => void,
    onError: (error: unknown) => void,
  ): ArrivalSubscription {
    let channel = new Channel<ArrivalNotification>();
    let id: string | undefined;
    let pending: Extract<ArrivalNotification, { type: 'ready' }> | undefined;
    let closed = false;
    let closing: Promise<void> | undefined;
    function receive(notification: ArrivalNotification) {
      if (closed) return;
      if (notification.type === 'failed') {
        pending = undefined;
        onError(new Error('Arrival worker stopped'));
      } else if (id === undefined) {
        pending = notification;
      } else {
        let url = `${convertFileSrc('arrivals', 'updraft')}/${id}.geojson`;
        onUpdate({ generation: notification.generation, url: `${url}?v=${notification.revision}` });
      }
    }
    channel.onmessage = receive;
    let ready = this.#invoke<string>('start_arrivals', { bounds, channel }).then(
      (subscriptionId) => {
        id = subscriptionId;
        if (pending) receive(pending);
        return id;
      },
      (error: unknown) => {
        if (!closed) onError(error);
        return undefined;
      },
    );
    return {
      async updateViewport(bounds) {
        let id = await ready;
        if (id !== undefined && !closed) await invoke('update_arrival_viewport', { id, bounds });
      },
      close() {
        if (closing) return closing;
        closed = true;
        channel.onmessage = () => {};
        closing = ready.then(async (id) => {
          if (id !== undefined) await invoke('stop_arrivals', { id });
        });
        return closing;
      },
    };
  }

  addExternalDevice(spec: ConnectionSpec): Promise<ExternalDeviceId> {
    return this.#invoke('add_external_device', { spec });
  }

  isDeveloperModeAlwaysOn(): Promise<boolean> {
    return invoke('is_developer_mode_always_on');
  }

  getBondedBluetoothDevices(): Promise<BondedBluetoothDevices> {
    return invoke('bonded_bluetooth_devices');
  }

  getInternalGpsStatus(): Promise<InternalGpsStatus | null> {
    return invoke('internal_gps_status');
  }

  getMicrophoneAccess(): Promise<boolean | null> {
    return invoke('microphone_access');
  }

  requestMicrophoneAccess(): Promise<void> {
    return invoke('request_microphone_access');
  }

  editExternalDevice(deviceId: ExternalDeviceId, spec: ConnectionSpec): Promise<void> {
    return this.#invoke('edit_external_device', { deviceId, spec });
  }

  setExternalDeviceEnabled(deviceId: ExternalDeviceId, enabled: boolean): Promise<void> {
    return this.#invoke('set_external_device_enabled', { deviceId, enabled });
  }

  deleteExternalDevice(deviceId: ExternalDeviceId): Promise<void> {
    return this.#invoke('delete_external_device', { deviceId });
  }

  openReplay(onReading: (fileName: string) => void): Promise<boolean> {
    let reading = new Channel<string>();
    reading.onmessage = onReading;
    return invoke('open_replay', { reading });
  }

  replayDebugRecording(name: string): Promise<boolean> {
    return invoke('replay_debug_recording', { name });
  }

  replayIgcLog(name: string): Promise<boolean> {
    return invoke('replay_igc_log', { name });
  }

  cancelReplay(): Promise<void> {
    return invoke('cancel_replay');
  }

  setReplayPlaying(playing: boolean): Promise<void> {
    return this.#invoke('set_replay_playing', { playing });
  }

  stepReplay(): Promise<void> {
    return this.#invoke('step_replay');
  }

  setReplaySpeed(speed: number): Promise<void> {
    return this.#invoke('set_replay_speed', { speed });
  }

  seekReplay(unixMilliseconds: number): Promise<void> {
    return this.#invoke('seek_replay', { unixMilliseconds });
  }

  stopReplay(): Promise<void> {
    return this.#invoke('stop_replay');
  }

  selectDataFile(): Promise<SelectedDataFile | null> {
    return invoke('select_data_file');
  }

  importDataFile(selectionId: string): Promise<SelectedDataFile> {
    return this.#invoke('import_data_file', { selectionId });
  }

  discardDataFile(selectionId: string): Promise<void> {
    return invoke('discard_data_file', { selectionId });
  }

  removeWaypoints(sourceName: string): Promise<void> {
    return this.#invoke('remove_waypoints', { sourceName });
  }

  setWaypointsEnabled(sourceName: string, enabled: boolean): Promise<void> {
    return this.#invoke('set_waypoints_enabled', { sourceName, enabled });
  }

  removeAirspace(sourceName: string): Promise<void> {
    return this.#invoke('remove_airspace', { sourceName });
  }

  setAirspaceEnabled(sourceName: string, enabled: boolean): Promise<void> {
    return this.#invoke('set_airspace_enabled', { sourceName, enabled });
  }

  setBasemapEnabled(sourceName: string, enabled: boolean): Promise<void> {
    return invoke('set_basemap_enabled', { sourceName, enabled });
  }

  setTerrainEnabled(sourceName: string, enabled: boolean): Promise<void> {
    return invoke('set_terrain_enabled', { sourceName, enabled });
  }

  removeTerrain(sourceName: string): Promise<void> {
    return invoke('remove_terrain', { sourceName });
  }

  removeBasemap(sourceName: string): Promise<void> {
    return invoke('remove_basemap', { sourceName });
  }

  subscribeDebugRecordingStatus(
    onUpdate: (status: DebugRecordingStatus) => void,
    onError: (error: unknown) => void,
  ): DebugRecordingSubscription {
    return subscribeStatus(
      'subscribe_debug_recording_status',
      'unsubscribe_debug_recording_status',
      onUpdate,
      onError,
    );
  }

  setDebugAudio(mode: AudioMode): Promise<void> {
    return invoke('set_debug_audio', { mode });
  }

  subscribeOgnStatus(
    onUpdate: (status: OgnStatus) => void,
    onError: (error: unknown) => void,
  ): OgnStatusSubscription {
    return subscribeStatus('subscribe_ogn_status', 'unsubscribe_ogn_status', onUpdate, onError);
  }

  subscribeIgcLogStatus(
    onUpdate: (status: IgcLogStatus) => void,
    onError: (error: unknown) => void,
  ): IgcLogSubscription {
    return subscribeStatus(
      'subscribe_igc_log_status',
      'unsubscribe_igc_log_status',
      onUpdate,
      onError,
    );
  }

  listIgcLogs(): Promise<StoredIgcLog[]> {
    return invoke('list_igc_logs');
  }

  stopIgcLog(): Promise<void> {
    return this.#invoke('stop_igc_log');
  }

  deleteIgcLog(name: string): Promise<void> {
    return invoke('delete_igc_log', { name });
  }

  shareIgcLog(name: string): Promise<void> {
    return invoke('share_igc_log', { name });
  }

  listDebugRecordings(): Promise<DebugRecordingFile[]> {
    return invoke('list_debug_recordings');
  }

  deleteDebugRecording(name: string): Promise<void> {
    return invoke('delete_debug_recording', { name });
  }

  shareDebugRecording(name: string, includeAudio = false): Promise<void> {
    return invoke('share_debug_recording', { name, ...(includeAudio && { includeAudio }) });
  }

  listLogFiles(): Promise<LogFile[]> {
    return invoke('list_log_files');
  }

  shareLogFile(name: string): Promise<void> {
    return invoke('share_log_file', { name });
  }

  quit(): Promise<void> {
    return invoke('quit');
  }

  changeSetting(change: ChangeSetting): Promise<void> {
    return this.#invoke('change_setting', { change });
  }

  setAutomaticLocale(locale: Locale): Promise<void> {
    return invoke('set_automatic_locale', { locale });
  }

  getAircraftPresets(): Promise<AircraftPresetFamily[]> {
    return invoke('get_aircraft_presets');
  }

  suggestAircraft(registration: string): Promise<AircraftSuggestions> {
    return invoke('suggest_aircraft', { registration });
  }

  addAircraft(aircraft: NewAircraft): Promise<AircraftId> {
    return this.#invoke('add_aircraft', { aircraft });
  }

  addAircraftConfiguration(
    aircraftId: AircraftId,
    name: string,
    source: AircraftConfigurationSource,
  ): Promise<AircraftConfigurationId> {
    return this.#invoke('add_aircraft_configuration', { aircraftId, name, source });
  }

  selectAircraft(aircraftId: AircraftId, configurationId: AircraftConfigurationId): Promise<void> {
    return this.#invoke('select_aircraft', { aircraftId, configurationId });
  }

  changeAircraft(aircraftId: AircraftId, change: AircraftChange): Promise<void> {
    return this.#invoke('change_aircraft', { aircraftId, change });
  }

  changePilot(pilotId: PilotId, change: PilotChange): Promise<void> {
    return this.#invoke('change_pilot', { pilotId, change });
  }

  setBuddyColor(radioId: RadioId, color: BuddyColor | null): Promise<void> {
    return this.#invoke('set_buddy_color', { radioId, color });
  }

  setEnteredValues(radioId: RadioId, values: EnteredValues): Promise<void> {
    return this.#invoke('set_entered_values', { radioId, values });
  }

  loadWeglideGlider(radioId: RadioId, position: LatLon): Promise<WeglideGlider | null> {
    return this.#invoke('load_weglide_glider', { radioId, ...position });
  }

  loadWeglideFlightTrack(radioId: RadioId): Promise<WeglideFlightTrack | null> {
    return this.#invoke('load_weglide_flight_track', { radioId });
  }

  storedWeglideFlightTrack(radioId: RadioId): Promise<StoredFlightTrack | null> {
    return this.#invoke('stored_weglide_flight_track', { radioId });
  }

  loadWeglidePicture(path: string): Promise<string> {
    return this.#invoke('load_weglide_picture', { path });
  }

  previewPolar(polar: PolarValues): Promise<PolarPreview> {
    return invoke('preview_polar', { polar });
  }

  calculateVneTable(vne: Vne, altitudesMeters: number[]): Promise<VneLimit[]> {
    return invoke('calculate_vne_table', { vne, altitudesMeters });
  }

  removeAircraft(aircraftId: AircraftId): Promise<void> {
    return this.#invoke('remove_aircraft', { aircraftId });
  }

  removeAircraftConfiguration(
    aircraftId: AircraftId,
    configurationId: AircraftConfigurationId,
  ): Promise<void> {
    return this.#invoke('remove_aircraft_configuration', { aircraftId, configurationId });
  }

  setMacCready(macCready: number): Promise<void> {
    return this.#invoke('set_mac_cready', { macCready });
  }

  useAutomaticMacCready(): Promise<void> {
    return this.#invoke('use_automatic_mac_cready');
  }

  setBugs(bugs: number): Promise<void> {
    return this.#invoke('set_bugs', { bugs });
  }

  setEngineRunRemoved(start: number, removed: boolean): Promise<void> {
    return this.#invoke('set_engine_run_removed', { start, removed });
  }

  startNewFlight(): Promise<void> {
    return this.#invoke('start_new_flight');
  }

  continueFlight(): Promise<void> {
    return this.#invoke('continue_flight');
  }

  setWater(total: number, start: Record<string, number>): Promise<void> {
    return this.#invoke('set_water', { total, start });
  }

  setTankWater(tank: string, liters: number): Promise<void> {
    return this.#invoke('set_tank_water', { tank, amount: liters });
  }

  setWaterDump(running: boolean): Promise<void> {
    return this.#invoke('set_water_dump', { running });
  }

  changeLoad(aircraftId: AircraftId, change: LoadChange): Promise<void> {
    return this.#invoke('change_load', { aircraftId, change });
  }

  setQnh(qnh: number): Promise<void> {
    return this.#invoke('set_qnh', { qnh });
  }

  subscribe(onTopics: TopicListener): () => void {
    let channel = new Channel<TopicMessage>();
    channel.onmessage = (message) => {
      let topics = message.type === 'state' ? message.topics : [message];
      let update: Parameters<TopicListener>[1] = 'topic';
      if (message.type === 'state') {
        update = message.mode === this.#mode ? 'seek' : 'mode';
        this.#mode = message.mode;
      }
      onTopics(topics, update);
      topics.forEach((topic) => this.#confirmReplayClock(topic));
    };

    let closed = false;
    void invoke('subscribe', { channel }).catch((error: unknown) => {
      if (!closed) {
        console.error('Failed to subscribe to the state stream', error);
      }
    });

    return () => {
      closed = true;
      channel.onmessage = () => {};
    };
  }

  /** Tells the replay that the page has applied all topics up to this clock. */
  #confirmReplayClock(topic: Topic): void {
    if (topic.topic !== 'replay' || !topic.value) return;
    let { unixMilliseconds } = topic.value;
    // The command only fails when the replay has ended, and then nothing waits for it.
    this.#invoke('confirm_replay_clock', { unixMilliseconds }).catch(() => {});
  }

  async getTrail(since: number): Promise<TrailSample[]> {
    let url = convertFileSrc('trail.json', 'updraft');
    return fetchJson('Trail', `${url}?since=${since}&mode=${this.#mode}`);
  }

  waypointImageUrl(waypointId: string, index: number, size: number): string {
    let url = convertFileSrc('waypoint-images', 'updraft');
    return `${url}/${waypointId}/${index}?size=${size}`;
  }

  async getReplayProfile(): Promise<ReplayProfile> {
    let url = convertFileSrc('replay-profile.json', 'updraft');
    return fetchJson('Replay profile', `${url}?mode=${this.#mode}`);
  }
}

/** Rejects when the response has an error status. `name` is the name of the resource. */
async function fetchJson<T>(name: string, url: string): Promise<T> {
  let response = await fetch(url);
  if (!response.ok) throw new Error(`${name} resource request failed with ${response.status}`);
  return response.json();
}

function subscribeStatus<T>(
  subscribe: string,
  unsubscribe: string,
  onUpdate: (status: T) => void,
  onError: (error: unknown) => void,
  args: Record<string, unknown> = {},
): { close(): Promise<void> } {
  let channel = new Channel<T>();
  channel.onmessage = onUpdate;
  let closed = false;
  let closing: Promise<void> | undefined;
  let ready = invoke(subscribe, { ...args, channel }).then(
    () => true,
    (error: unknown) => {
      channel.onmessage = () => {};
      if (!closed) onError(error);
      return false;
    },
  );
  return {
    close() {
      if (closing) return closing;
      closed = true;
      channel.onmessage = () => {};
      closing = ready.then(async (registered) => {
        if (registered) await invoke(unsubscribe, { ...args, channelId: channel.id });
      });
      return closing;
    },
  };
}
