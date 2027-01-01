import type { AirspaceFeature } from '#lib/airspace.js';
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
import type { PositionGlide } from '#lib/protocol/generated/PositionGlide.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';
import type { TargetPreview } from '#lib/protocol/generated/TargetPreview.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskName } from '#lib/protocol/generated/TaskName.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrailSample } from '#lib/protocol/generated/TrailSample.js';
import type { Vne } from '#lib/protocol/generated/Vne.js';
import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';
import type { WaypointFeature } from '#lib/waypoints.js';
import type { BondedBluetoothDevices } from './bonded-bluetooth-devices';
import type { InternalGpsStatus } from './internal-gps-status';

/**
 * Receives the topics that must appear in one update.
 *
 * - `mode`: the first call for a mode, with the current value of every topic. These values replace
 *   everything from the previous mode.
 * - `seek`: the end of a seek, also with the current value of every topic. The trail and the traffic
 *   of the previous position are no longer valid.
 * - `topic`: one changed topic.
 */
export type TopicListener = (topics: Topic[], update: 'mode' | 'seek' | 'topic') => void;
const OPEN_REPLAY_ERRORS = ['unusable', 'severalSections', 'noData'] as const;

/**
 * The reason why the app cannot open a replay.
 *
 * - `unusable`: The file is damaged or has another format, or another failure occurred.
 * - `severalSections`: The debug recording has more than one pcapng section.
 * - `noData`: The debug recording has no data for a replay.
 */
export type OpenReplayError = (typeof OPEN_REPLAY_ERRORS)[number];

/** Returns the reason from a rejection of a command that opens a replay. */
export function openReplayError(error: unknown): OpenReplayError {
  return OPEN_REPLAY_ERRORS.find((it) => it === error) ?? 'unusable';
}

/** The altitudes and the engine runs of a complete replay file. All times are Unix milliseconds. */
export type ReplayProfile = {
  start: number;
  /** The time at which the playback ends. */
  end: number;
  /** `null` when the file has no GPS position. */
  firstFix: number | null;
  /**
   * The altitudes from the first fix on, in the order of their times. They are GPS altitudes above
   * MSL, or pressure altitudes when the GPS altitude is missing.
   */
  points: { unixMilliseconds: number; altitudeMeters: number }[];
  /**
   * The confirmed engine runs in time order, also the removed ones and when the active aircraft has no
   * engine. `id` is the `start` of the `TrailEngineRun`. In a debug recording, it can differ from `start`,
   * which is a time of the replay clock.
   */
  engineRuns: { id: number; start: number; stop: number }[];
};
/** Unwrapped map bounds: west, south, east, north, with east at least west. */
export type MapViewport = [number, number, number, number];
export type ArrivalUpdate = { generation: number; url: string };
export type ArrivalSubscription = {
  updateViewport(bounds: MapViewport): Promise<void>;
  close(): Promise<void>;
};
export type BasemapStatus = {
  generation: number;
  sources: { sourceName: string; type: 'active' | 'disabled' | 'unavailable' }[];
};
export type BasemapSubscription = { close(): Promise<void> };
export type ManagedFileDetails = {
  size: number;
  /** File modification time in Unix milliseconds. */
  modifiedAt: number;
};
export type TerrainStatus = {
  generation: number;
  sources: { sourceName: string; type: 'active' | 'disabled' | 'unavailable' }[];
};
export type TerrainSubscription = { close(): Promise<void> };
/** The layers of the weather view. */
export type WeatherLayer = 'satellite' | 'rain';
export type WeatherImage = {
  /** The UTC of the image. */
  unixMilliseconds: number;
  /** The loaded satellite tiles, or the loaded blocks of the radar file. */
  tiles: WeatherTile[];
};
/**
 * The Web Mercator coordinates of a satellite tile, or the position of a block in the radar file.
 *
 * The map requests satellite tiles by these coordinates. For rain, it requests Web Mercator tiles that
 * the shell renders from the blocks.
 */
export type WeatherTile = {
  /** The zoom level of a satellite tile, and 0 for a block. */
  zoom: number;
  x: number;
  y: number;
};
/** The visible part of the map in the weather view. */
export type WeatherViewport = { bounds: MapViewport; zoom: number };
export type PastWeatherImage = WeatherImage & {
  /**
   * The reason for missing tiles on the visible map, or `null` without a reason to tell the pilot.
   * Only the selected image has a reason.
   *
   * `unavailable` means that the server does not deliver the visible tiles, and that the map shows no
   * tile of this image.
   */
  gaps: 'loading' | 'unavailable' | null;
};
/** The images of a layer of the weather view. */
export type WeatherLayerStatus = {
  /** The image that the view shows without a selection, or `null` until the first tile has loaded. */
  image: WeatherImage | null;
  /**
   * The images before `image` that the pilot can select, the oldest one first. The list has an entry
   * for each time, also without a loaded tile.
   */
  pastImages: PastWeatherImage[];
  /**
   * The reason why no newer tiles load, or `null` without a known problem.
   *
   * `offline` means that there is no network or that the server is not reachable. `unavailable`
   * means that the server does not deliver the images. `noCoverage` means that the visible map is
   * outside the area of the source.
   */
  problem: 'offline' | 'unavailable' | 'noCoverage' | null;
};
export type WeatherLayerSubscription = { close(): Promise<void> };
/**
 * Whether the requests for WeGlide Live traffic work.
 *
 * A request cycle covers one or two areas. It fails if the request for one of them fails.
 */
export type OgnStatus = {
  /**
   * The app sends no requests in the state `paused`. The state is `waiting` until the first request
   * cycle after the start or after a pause ends. Then it shows whether the last cycle failed.
   *
   * `noArea` means that the app knows neither the visible part of the map nor its own position.
   * `error` is an English text without the requested URL.
   */
  state:
    | { type: 'paused'; reason: 'disabled' | 'noNetwork' | 'noArea' }
    | { type: 'waiting' }
    | { type: 'working' }
    | { type: 'failing'; error: string };
  /**
   * The last request cycle that did not fail, with its end in Unix milliseconds and the number of
   * usable reports. It stays during a pause and during failures.
   */
  lastSuccess: { unixMilliseconds: number; reports: number } | null;
};
export type OgnStatusSubscription = { close(): Promise<void> };
/** What WeGlide knows about a glider today. */
export type WeglideGlider = {
  /** `null` before the first takeoff of the day. */
  flight: WeglideFlight | null;
  /** `null` if no WeGlide account is linked to the glider. */
  pilot: WeglidePilot | null;
};
export type WeglideFlight = {
  takeoffUnixMilliseconds: number;
  /** The name of the airfield of the takeoff. */
  airfield: string | null;
  /** The scored distance. */
  distanceMeters: number;
  averageSpeedMetersPerSecond: number;
};
export type WeglidePilot = {
  name: string;
  /** The path of the profile picture for `loadWeglidePicture()`. */
  picture: string | null;
};
/** The positions of a glider today. WeGlide normally starts a new record for each flight. */
export type WeglideFlightTrack = {
  /** The current time on the clock of WeGlide, which also gives the times of the points. */
  serverUnixMilliseconds: number;
  /** The parts between the gaps in the reception, with the oldest first. Each part has a point. */
  parts: WeglideTrackPoint[][];
};
/** A flight track from an earlier request. */
export type StoredFlightTrack = {
  /**
   * The time since the answer of WeGlide. It can be negative if the clock of the device went back since
   * then.
   */
  ageMilliseconds: number;
  track: WeglideFlightTrack;
};
export type WeglideTrackPoint = {
  unixMilliseconds: number;
  position: LatLon;
  altitudeMslMeters: number;
};
/** Terrain and glide values at a position. */
export type PositionInspection = {
  /** The terrain elevation in meters MSL, or `null` without active terrain at the position. */
  terrainElevationMeters: number | null;
  /** The glide values, or `null` without a terrain elevation, a GPS position, or a fused altitude. */
  glide: PositionGlide | null;
};
/** The airspaces and waypoints at a selected map position. */
export type NearbyFeatures = {
  /** The airspaces that contain the position, in catalog order. */
  airspaces: AirspaceFeature[];
  /** The waypoints within the search radius, closest first. */
  waypoints: WaypointFeature[];
};
/** The horizontal distance from a position to the boundary of one airspace. */
export type AirspaceDistance = {
  /** Whether the airspace contains the position. */
  inside: boolean;
  /** The distance to the closest boundary point in meters. */
  distanceMeters: number;
};
export type EnrouteCatalogEntry = {
  path: string;
  countryCode: string;
  continent: 'africa' | 'asia' | 'oceania' | 'europe' | 'northAmerica' | 'southAmerica';
  size: number;
  /** Publication date in YYYY-MM-DD format. */
  publicationDate: string;
};
export type EnrouteCatalogStatus = {
  cached: {
    entries: EnrouteCatalogEntry[];
    /** Unix timestamp in milliseconds. */
    checkedAt: number;
  } | null;
  refreshing: boolean;
  error: boolean;
};
export type EnrouteCatalogSubscription = { close(): Promise<void> };
export type EnrouteDownloadStatus =
  | { path: string; type: 'queued' }
  | { path: string; type: 'downloading'; downloaded: number; total: number }
  | { path: string; type: 'failed' };
export type EnrouteDownloadSubscription = { close(): Promise<void> };
/** `auto` records only around engine noise. */
export type AudioMode = 'off' | 'auto' | 'on';
export type AudioStatus = {
  /** The choice of the pilot. Only the recording state indicates live capture. */
  mode: AudioMode;
  state: 'recording' | 'stopped' | 'budget' | 'reserve' | 'permission' | 'gap' | 'failed' | null;
  /** Mono PCM frames at 48 kHz in this segment. */
  frames: number;
  bytes: number;
  low: boolean;
};
export type DebugRecordingStatus = {
  /** Absent on platforms without microphone recording. */
  audio?: AudioStatus;
  /** The name of the file that is being written. */
  activeFile: string | null;
  /** The error of the last attempt, until a new attempt succeeds or the recording is stopped. */
  lastError: string | null;
};
export type DebugRecordingSubscription = { close(): Promise<void> };
export type DebugRecordingFile = {
  name: string;
  /** UTC start time in Unix milliseconds. */
  startedAt: number;
  /** Total bytes, including incomplete audio. */
  size: number;
  /** Segment names in capture order. Interrupted writes end in .part. */
  audio?: string[];
};
/** The log file of the app for one UTC day. */
export type LogFile = {
  name: string;
  /** The start of the UTC day in Unix milliseconds. */
  date: number;
  /** The size in bytes. */
  size: number;
};
export type IgcLogStatus = {
  /** The log that the app writes now. The takeoff is in Unix milliseconds. */
  openLog: { takeoff: number } | null;
  /** The last attempt to store text failed. The app tries again every 10 s. */
  writeFailed: boolean;
  missingKey: MissingKey | null;
};
/**
 * Why new IGC logs stay unsigned on Android. With `preparing`, the app creates a key for the next log
 * now. The other values show why the last attempt failed. `revoked` means that Google no longer trusts
 * the keys of the phone.
 */
export type MissingKey = 'preparing' | 'noInternet' | 'revoked' | 'failed';
export type IgcLogSubscription = { close(): Promise<void> };
/** An IGC log that the app does not write now. */
export type StoredIgcLog = {
  name: string;
  /** The start of the UTC date in the name, in Unix milliseconds. */
  date: number;
  /**
   * The takeoff in Unix milliseconds and the duration in seconds. It is `null` when the file is
   * unreadable or has no usable time.
   */
  flight: { takeoff: number; duration: number } | null;
  signed: boolean;
};
export type SelectedDataFile = {
  selectionId: string;
  sourceName: string;
  dataType: 'airspace' | 'waypoints';
};

/**
 * The only boundary between the frontend and the Rust shell.
 *
 * Components never import an implementation of this. The layout receives
 * one, so tests and browser-only development can substitute the fake.
 * Mutation promises report command completion. Subscription updates replace
 * shared frontend state.
 */
export interface UpdraftClient {
  saveTask(): Promise<boolean>;
  /**
   * Changes the open task. Returns false if the app could not save the change. It rejects when the task
   * with this ID is not open, or when the core rejects the command.
   */
  changeTask(taskId: TaskId, command: TaskCommand): Promise<boolean>;
  /**
   * Returns the values for the target of an AAT area at another place. It does not change the task. A place outside of
   * the area gives the nearest place in it. It rejects when the task with this ID is not open, and when the point
   * is not an area.
   */
  previewTarget(taskId: TaskId, id: number, position: LatLon): Promise<TargetPreview>;
  /**
   * Opens another task. Returns false if the app could not save this. It rejects in a replay and
   * without a task with this ID.
   */
  openTask(taskId: TaskId): Promise<boolean>;
  /** Opens a new empty task. Returns false if the app could not save this. It rejects in a replay. */
  openNewTask(): Promise<boolean>;
  /**
   * Opens a copy of a task. Returns false if the app could not save this. It rejects in a replay and
   * without a task with a point and with this ID.
   */
  copyTask(taskId: TaskId): Promise<boolean>;
  /**
   * Opens a copy of the task at takeoff. Returns false if the app could not save this. It rejects in a
   * replay and without such a task.
   */
  copyTaskAtTakeoff(): Promise<boolean>;
  /**
   * Removes a task, and opens an empty one when it was the open one. Returns false if the app could not save
   * this. It rejects in a replay and without a task with a point and with this ID.
   */
  removeTask(taskId: TaskId): Promise<boolean>;
  /**
   * Brings a removed task back as a task that is not open. Returns false if the app could not save this. It
   * rejects in a replay and without a removed task with this ID. A restart of the app loses the removed tasks.
   */
  undoTaskRemoval(taskId: TaskId): Promise<boolean>;
  /**
   * Changes the name of a task, or removes it with `null`. Returns false if the app could not save this.
   * It rejects in a replay, without a task with this ID, and for a name that is empty or has spaces around
   * it.
   */
  renameTask(taskId: TaskId, name: TaskName | null): Promise<boolean>;
  /** Adds a pin. Returns false if the live change could not be saved. */
  pinTarget(target: NavigationTarget): Promise<boolean>;
  /** Removes a pin. Returns false if the live change could not be saved. */
  unpinTarget(id: number): Promise<boolean>;
  /** Applies the target. Returns false if persistence fails. */
  setNavigationTarget(target: NavigationTarget | null): Promise<boolean>;
  /** Samples the terrain at a position and calculates the glide from the current ownship state. */
  inspectPosition(position: LatLon): Promise<PositionInspection>;
  /**
   * Finds the airspaces that contain a position and the waypoints within a
   * radius of it. The radius does not apply to the airspaces. Rejects for
   * coordinates outside the valid ranges, or when the backend driver stopped.
   */
  nearbyFeatures(position: LatLon, waypointRadiusMeters: number): Promise<NearbyFeatures>;
  /**
   * Measures the distance from a position to the airspace with a GeoJSON ID of
   * the airspace resource. Resolves to `null` if the ID does not identify an
   * airspace of the current catalog generation.
   */
  airspaceDistance(id: string, position: LatLon): Promise<AirspaceDistance | null>;
  /** Delivers the initial inventory and later changes. Reports registration failures through onError. */
  subscribeBasemaps(
    onUpdate: (status: BasemapStatus) => void,
    onError: (error: unknown) => void,
  ): BasemapSubscription;
  /** Delivers terrain inventory snapshots. Reports registration failures through onError. */
  subscribeTerrain(
    onUpdate: (status: TerrainStatus) => void,
    onError: (error: unknown) => void,
  ): TerrainSubscription;
  /** Delivers the images of a layer of the weather view. Reports registration failures through onError. */
  subscribeWeatherLayer(
    layer: WeatherLayer,
    onUpdate: (status: WeatherLayerStatus) => void,
    onError: (error: unknown) => void,
  ): WeatherLayerSubscription;
  /**
   * Delivers the status of the WeGlide Live requests now and after each change, also during a
   * replay. Reports registration failures through `onError`.
   */
  subscribeOgnStatus(
    onUpdate: (status: OgnStatus) => void,
    onError: (error: unknown) => void,
  ): OgnStatusSubscription;
  /** Delivers cached catalog and refresh status. Reports registration failures through onError. */
  subscribeEnrouteCatalog(
    onUpdate: (status: EnrouteCatalogStatus) => void,
    onError: (error: unknown) => void,
  ): EnrouteCatalogSubscription;
  /** Delivers queue snapshots. Reports registration failures through onError. */
  subscribeEnrouteDownloads(
    onUpdate: (status: EnrouteDownloadStatus[]) => void,
    onError: (error: unknown) => void,
  ): EnrouteDownloadSubscription;
  /** Resolves when the queue accepts the selection, before transfers complete. */
  downloadEnrouteFiles(paths: string[]): Promise<void>;
  cancelEnrouteDownload(path: string): Promise<void>;
  refreshEnrouteCatalog(): Promise<void>;
  getEnrouteBasemapUpdates(): Promise<string[]>;
  getEnrouteTerrainUpdates(): Promise<string[]>;
  getBasemapFileDetails(sourceName: string): Promise<ManagedFileDetails>;
  getTerrainFileDetails(sourceName: string): Promise<ManagedFileDetails>;
  /** Reports startup and worker failures through onError. Command promises report their own failures. */
  subscribeArrivals(
    bounds: MapViewport,
    onUpdate: (update: ArrivalUpdate) => void,
    onError: (error: unknown) => void,
  ): ArrivalSubscription;
  /** Sets the visible part of the map, for which the app requests WeGlide Live traffic. */
  setTrafficViewport(bounds: MapViewport): Promise<void>;
  /**
   * Sets the visible part of a layer in the weather view, or `null` when the view closes. The images
   * for this part load only while the view is open.
   */
  setWeatherViewport(layer: WeatherLayer, viewport: WeatherViewport | null): Promise<void>;
  /**
   * Selects the past image of a layer for which the app loads the missing tiles, or `null` for the
   * newest image. The selection ends when the weather view closes.
   */
  selectWeatherImage(layer: WeatherLayer, unixMilliseconds: number | null): Promise<void>;
  /** Adds an enabled external device. */
  addExternalDevice(spec: ConnectionSpec): Promise<ExternalDeviceId>;
  /** Resolves to true in debug and nightly builds, in which developer mode is always on. */
  isDeveloperModeAlwaysOn(): Promise<boolean>;
  /** Queries the current platform-owned bonded Bluetooth state. */
  getBondedBluetoothDevices(): Promise<BondedBluetoothDevices>;
  /** Queries the state of the internal GPS. It is null on desktop and while a start is pending. */
  getInternalGpsStatus(): Promise<InternalGpsStatus | null>;
  /** Resolves to whether the app can use the microphone, or to null on desktop. */
  getMicrophoneAccess(): Promise<boolean | null>;
  /**
   * Asks the pilot for access to the microphone if it is missing. Resolves after any answer, also
   * after a refusal.
   */
  requestMicrophoneAccess(): Promise<void>;
  /** Replaces one external-device connection specification. */
  editExternalDevice(deviceId: ExternalDeviceId, spec: ConnectionSpec): Promise<void>;
  /** Enables or disables one external device. */
  setExternalDeviceEnabled(deviceId: ExternalDeviceId, enabled: boolean): Promise<void>;
  /** Deletes one configured external device. */
  deleteExternalDevice(deviceId: ExternalDeviceId): Promise<void>;
  /**
   * Starts delivering topics to `onTopics`.
   *
   * The returned function stops local delivery. It does not tell the Rust
   * side to stop sending: the driver prunes a subscriber only when a send
   * to it fails, which happens when the webview goes away. That is enough
   * while the layout owns the only subscription and never unmounts.
   */
  subscribe(onTopics: TopicListener): () => void;
  /** Reads the flight recording samples with a UTC at or after `since` in Unix milliseconds. */
  getTrail(since: number): Promise<TrailSample[]>;
  /**
   * Returns the URL of an image of a waypoint. `waypointId` and `index` select the image, and
   * `index` counts from 0. A larger image is scaled down to at most
   * `size` pixels in width and height. The request fails for an image that cannot be shown.
   */
  waypointImageUrl(waypointId: string, index: number, size: number): string;
  changeSetting(change: ChangeSetting): Promise<void>;
  /** Reports the locale that the page uses while the settings have none. */
  setAutomaticLocale(locale: Locale): Promise<void>;
  /** Lists all aircraft presets, grouped by family. */
  getAircraftPresets(): Promise<AircraftPresetFamily[]>;
  /** Searches the registration in the FlarmNet database on the device. */
  suggestAircraft(registration: string): Promise<AircraftSuggestions>;
  /** Adds an aircraft and returns its ID. Rejects incomplete values. */
  addAircraft(aircraft: NewAircraft): Promise<AircraftId>;
  /**
   * Adds a configuration to an aircraft and returns its ID. Rejects a blank name and the name of
   * another configuration.
   */
  addAircraftConfiguration(
    aircraftId: AircraftId,
    name: string,
    source: AircraftConfigurationSource,
  ): Promise<AircraftConfigurationId>;
  /** Makes a configuration of an aircraft the active one. Rejects an unknown configuration. */
  selectAircraft(aircraftId: AircraftId, configurationId: AircraftConfigurationId): Promise<void>;
  /** Changes one value of an aircraft. Rejects a blank registration and an unusable polar. */
  changeAircraft(aircraftId: AircraftId, change: AircraftChange): Promise<void>;
  /** Returns the curve and the performance values of a polar before the pilot saves it. */
  previewPolar(polar: PolarValues): Promise<PolarPreview>;
  /**
   * Returns the never-exceed speed for a constant true airspeed, without the own table. The result
   * contains only the altitudes above the altitude of the constant speed.
   */
  calculateVneTable(vne: Vne, altitudesMeters: number[]): Promise<VneLimit[]>;
  /** Changes one value of a pilot. Rejects a mass that is not above zero. */
  changePilot(pilotId: PilotId, change: PilotChange): Promise<void>;
  /** Marks the aircraft with a radio ID as a buddy, or removes the mark with `null`. */
  setBuddyColor(radioId: RadioId, color: BuddyColor | null): Promise<void>;
  /**
   * Replaces all data that the pilot entered for the aircraft with a radio ID. The core does not
   * store a value that is equal to the received one. Rejects a frequency outside the band.
   */
  setEnteredValues(radioId: RadioId, values: EnteredValues): Promise<void>;
  /**
   * Loads the flight of today and the pilot of a glider from WeGlide. `position` is the last known
   * position of the glider. Returns `null` if WeGlide does not know the glider, and without a
   * network. Rejects after a failed request and during a replay.
   */
  loadWeglideGlider(radioId: RadioId, position: LatLon): Promise<WeglideGlider | null>;
  /**
   * Loads the positions of a glider today from WeGlide. Returns `null` if WeGlide has none. Rejects
   * after a failed request, without a network, and during a replay.
   */
  loadWeglideFlightTrack(radioId: RadioId): Promise<WeglideFlightTrack | null>;
  /**
   * Returns the last flight track of a glider that `loadWeglideFlightTrack()` loaded, without a
   * request and also after a restart. Returns `null` if there is none from the last 6 hours. Rejects
   * during a replay.
   */
  storedWeglideFlightTrack(radioId: RadioId): Promise<StoredFlightTrack | null>;
  /**
   * Loads the profile picture of a pilot from WeGlide as a data URL. Rejects after a failed request
   * and during a replay.
   */
  loadWeglidePicture(path: string): Promise<string>;
  /** Removes an aircraft. Rejects the active aircraft. */
  removeAircraft(aircraftId: AircraftId): Promise<void>;
  /** Removes a configuration of an aircraft. Rejects the active and the last one. */
  removeAircraftConfiguration(
    aircraftId: AircraftId,
    configurationId: AircraftConfigurationId,
  ): Promise<void>;
  /** Sets MC in m/s, which also turns its automatic mode off. */
  setMacCready(macCready: number): Promise<void>;
  useAutomaticMacCready(): Promise<void>;
  /**
   * Removes the engine run with this start in Unix milliseconds from the trail, the contest scores, and the
   * automatic MC, or brings it back. Rejects when the mode has ended.
   */
  setEngineRunRemoved(start: number, removed: boolean): Promise<void>;
  /** Answers the flight boundary question with New flight. */
  startNewFlight(): Promise<void>;
  /** Answers the flight boundary question with Continue flight. */
  continueFlight(): Promise<void>;
  setBugs(bugs: number): Promise<void>;
  /**
   * Sets the water in all tanks together, in liters. `start` has the liters in each tank
   * by its name and gives the ratio between the tanks.
   */
  setWater(total: number, start: Record<string, number>): Promise<void>;
  /** Sets the water in the tank with this name, in liters. */
  setTankWater(tank: string, liters: number): Promise<void>;
  /** Starts or stops the estimated dump of the water in flight. */
  setWaterDump(running: boolean): Promise<void>;
  /** Changes the second person or the baggage in an aircraft. */
  changeLoad(aircraftId: AircraftId, change: LoadChange): Promise<void>;
  /** Sets the QNH in hPa. Rejects a value outside 850 hPa to 1100 hPa. */
  setQnh(qnh: number): Promise<void>;
  /**
   * Lets the pilot select a replay file and shows its replay. `onReading` gets the file name
   * before the app reads the file.
   *
   * Resolves to `false` if the pilot selected no file or cancelled. Otherwise rejects with an
   * `OpenReplayError`.
   */
  openReplay(onReading: (fileName: string) => void): Promise<boolean>;
  /**
   * Shows the replay of a stored debug recording.
   *
   * Resolves to `false` if the pilot cancelled. Otherwise rejects with an `OpenReplayError`, also
   * for the file that is being written.
   */
  replayDebugRecording(name: string): Promise<boolean>;
  /**
   * Shows the replay of an IGC log.
   *
   * Resolves to `false` if the pilot cancelled. Otherwise rejects with an `OpenReplayError`.
   */
  replayIgcLog(name: string): Promise<boolean>;
  /** Cancels the opening of a replay while it runs. */
  cancelReplay(): Promise<void>;
  /** Starts or pauses the shown replay. */
  setReplayPlaying(playing: boolean): Promise<void>;
  /** Advances the paused replay to the next GPS fix, or by 10 s when no fix arrives sooner. */
  stepReplay(): Promise<void>;
  /** Plays the shown replay at a whole multiple of the speed of the flight. */
  setReplaySpeed(speed: number): Promise<void>;
  /**
   * Moves the shown replay to a time in Unix milliseconds. Resolves before the end of the seek. The
   * listener of `subscribe()` then gets all topics.
   */
  seekReplay(unixMilliseconds: number): Promise<void>;
  /** Reads the profile of the shown replay. It does not change until the replay ends. */
  getReplayProfile(): Promise<ReplayProfile>;
  /** Ends the shown replay and shows normal mode. */
  stopReplay(): Promise<void>;
  selectDataFile(): Promise<SelectedDataFile | null>;
  importDataFile(selectionId: string): Promise<SelectedDataFile>;
  discardDataFile(selectionId: string): Promise<void>;
  removeWaypoints(sourceName: string): Promise<void>;
  setWaypointsEnabled(sourceName: string, enabled: boolean): Promise<void>;
  removeAirspace(sourceName: string): Promise<void>;
  setAirspaceEnabled(sourceName: string, enabled: boolean): Promise<void>;
  setBasemapEnabled(sourceName: string, enabled: boolean): Promise<void>;
  setTerrainEnabled(sourceName: string, enabled: boolean): Promise<void>;
  removeBasemap(sourceName: string): Promise<void>;
  removeTerrain(sourceName: string): Promise<void>;
  /** Delivers the debug recording status. Reports registration failures through onError. */
  subscribeDebugRecordingStatus(
    onUpdate: (status: DebugRecordingStatus) => void,
    onError: (error: unknown) => void,
  ): DebugRecordingSubscription;
  /**
   * Saves the microphone setting and applies it to the open debug recording.
   * Rejects on permission denial, a save failure, or an unconfirmed stop.
   * The status subscription reports the actual capture state.
   */
  setDebugAudio(mode: AudioMode): Promise<void>;
  /**
   * Delivers the status of the IGC log now, after each change, and after each signature of a file,
   * also during a replay. Reports registration failures through `onError`.
   */
  subscribeIgcLogStatus(
    onUpdate: (status: IgcLogStatus) => void,
    onError: (error: unknown) => void,
  ): IgcLogSubscription;
  /** Lists the finished IGC logs, newest flight first. */
  listIgcLogs(): Promise<StoredIgcLog[]>;
  /**
   * Ends the open IGC log. The status changes when the app has written the end, or when it
   * could not write it. Rejects during a replay.
   */
  stopIgcLog(): Promise<void>;
  /**
   * Deletes a finished IGC log. Rejects when an app instance still writes the file. Resolves when the
   * file is already gone.
   */
  deleteIgcLog(name: string): Promise<void>;
  /** Opens the share sheet on Android or shows the file in the file manager on desktop. */
  shareIgcLog(name: string): Promise<void>;
  /** Lists the debug recordings, newest first. */
  listDebugRecordings(): Promise<DebugRecordingFile[]>;
  /** Deletes a debug recording and its audio. Rejects for a file that is being written. */
  deleteDebugRecording(name: string): Promise<void>;
  /**
   * Opens the share sheet on Android or shows the file in the file manager on
   * desktop. Audio requires explicit selection. Rejects for an active recording.
   */
  shareDebugRecording(name: string, includeAudio?: boolean): Promise<void>;
  /** Lists the log files of the app, newest first. */
  listLogFiles(): Promise<LogFile[]>;
  /**
   * Opens the share sheet on Android or shows the file in the file manager on desktop. This also
   * works for the file that the app writes now. Rejects for a missing file.
   */
  shareLogFile(name: string): Promise<void>;
  /**
   * Stops the platform session and ends the app.
   *
   * The promise reports that the shell accepted the quit. It does not report
   * that the app ended, because the process goes away underneath it.
   */
  quit(): Promise<void>;
}
