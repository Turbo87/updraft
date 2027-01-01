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

import { presetFamiliesFixture, suggestionsFixture } from '#lib/aircraft-presets.fixture.js';
import { aircraftFixture } from '#lib/aircraft.fixture.js';
import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
import { loadFixture } from '#lib/load.fixture.js';
import { pilotsFixture } from '#lib/pilots.fixture.js';
import { previewPolarFixture } from '#lib/polar.fixture.js';
import { replayProfileFixture } from '#lib/replay/profile.fixture.js';
import { defaultSettings } from '#lib/settings.js';
import { EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import { NavigationStore } from '#lib/stores/navigation.svelte.js';
import { publishedTaskFixture, taskValuesFixture } from '#lib/task/task.fixture.js';
import { calculateVneTableFixture } from '#lib/vne.fixture.js';

/** Initial platform state for browser development. */
export type FakeClientOptions = {
  bondedBluetoothDevices?: BondedBluetoothDevices;
  /** Whether the app behaves like a debug or nightly build. */
  developerModeAlwaysOn?: boolean;
};

/** The name and the arguments of a call to one of the client methods in `Method`. */
type Call<Method extends keyof UpdraftClient> = {
  [M in Method]: [M, ...Parameters<UpdraftClient[M]>];
}[Method];

/**
 * A navigation, pin, or task command call that the fake client records.
 * The fake client does not change state or emit topics for these commands.
 */
export type NavigationCommand = Call<
  | 'saveTask'
  | 'changeTask'
  | 'openTask'
  | 'openNewTask'
  | 'copyTask'
  | 'copyTaskAtTakeoff'
  | 'removeTask'
  | 'undoTaskRemoval'
  | 'renameTask'
  | 'pinTarget'
  | 'unpinTarget'
  | 'setNavigationTarget'
>;

/**
 * A settings, aircraft, pilot, traffic record, glide performance, load, or QNH command call that
 * the fake client records. The fake client does not validate, change state, or emit topics for these
 * commands.
 */
export type SettingsCommand = Call<
  | 'changeSetting'
  | 'addAircraft'
  | 'addAircraftConfiguration'
  | 'selectAircraft'
  | 'changeAircraft'
  | 'changePilot'
  | 'setBuddyColor'
  | 'setEnteredValues'
  | 'removeAircraft'
  | 'removeAircraftConfiguration'
  | 'setMacCready'
  | 'useAutomaticMacCready'
  | 'setBugs'
  | 'setWater'
  | 'setTankWater'
  | 'setWaterDump'
  | 'changeLoad'
  | 'setQnh'
>;

/**
 * An external device command call that the fake client records.
 * The fake client does not change state or emit topics for these commands.
 */
export type ExternalDeviceCommand = Call<
  'addExternalDevice' | 'editExternalDevice' | 'setExternalDeviceEnabled' | 'deleteExternalDevice'
>;

/**
 * An airspace or waypoint file command call that the fake client records.
 * The fake client does not change state or emit topics for these commands.
 */
export type DataFileCommand = Call<
  'setAirspaceEnabled' | 'removeAirspace' | 'setWaypointsEnabled' | 'removeWaypoints'
>;

/**
 * An engine run command call or an answer to the flight boundary question that the fake client records.
 * The fake client closes the question for each answer. It does not change the engine runs.
 */
export type FlightCommand = Call<'setEngineRunRemoved' | 'startNewFlight' | 'continueFlight'>;

/**
 * An IGC log command call that the fake client records.
 * The fake client does not change the status or the list for these commands.
 */
export type IgcLogCommand = Call<'stopIgcLog' | 'shareIgcLog'>;

/**
 * A replay command call that the fake client records.
 * The fake client does not change state or emit topics for these commands.
 * The call of `openReplay()` does not contain the callback, which `replayOpening` holds.
 */
export type ReplayCommand =
  | ['openReplay']
  | Call<
      | 'replayDebugRecording'
      | 'replayIgcLog'
      | 'cancelReplay'
      | 'setReplayPlaying'
      | 'stepReplay'
      | 'setReplaySpeed'
      | 'seekReplay'
      | 'stopReplay'
    >;

/**
 * The first value of each topic.
 * Traffic has no entry, because each new subscriber receives an empty traffic snapshot.
 */
type StartValues = {
  [K in Exclude<Topic['topic'], 'traffic'>]: Extract<Topic, { topic: K }>['value'];
};

class FakeWeatherLayer {
  #status: WeatherLayerStatus = { image: null, pastImages: [], problem: null };
  #listeners = new Set<(status: WeatherLayerStatus) => void>();
  /** The visible part of the layer, or `null` while the weather view is closed. */
  viewport: WeatherViewport | null = null;
  /** The Unix milliseconds of the selected past image, or `null` for the newest one. */
  selected: number | null = null;

  subscribe(onUpdate: (status: WeatherLayerStatus) => void): WeatherLayerSubscription {
    return subscribeStatus(this.#status, this.#listeners, onUpdate);
  }

  emit(status: WeatherLayerStatus): void {
    this.#status = status;
    for (let listener of this.#listeners) listener(status);
  }
}

/** Drives the frontend without a Rust process behind it. */
export class FakeClient implements UpdraftClient {
  readonly flightCommands: FlightCommand[] = [];
  readonly settingsCommands: SettingsCommand[] = [];
  readonly externalDeviceCommands: ExternalDeviceCommand[] = [];
  readonly dataFileCommands: DataFileCommand[] = [];
  readonly navigationCommands: NavigationCommand[] = [];
  readonly replayCommands: ReplayCommand[] = [];
  /** The latest call of `openReplay()`, which waits for its result. */
  replayOpening: {
    onReading: (fileName: string) => void;
    resolve: (shown: boolean) => void;
    reject: (error: unknown) => void;
  } | null = null;
  /** The profile that `getReplayProfile()` serves. */
  replayProfile = replayProfileFixture();
  /** The value that `isDeveloperModeAlwaysOn()` serves. */
  developerModeAlwaysOn: boolean;
  #navigationReplies: boolean[] = [];
  /** Sets the results of the next navigation commands. Later commands reply true. */
  queueNavigationReplies(...replies: boolean[]): void {
    this.#navigationReplies.push(...replies);
  }
  #reply(command: NavigationCommand): boolean {
    this.navigationCommands.push(command);
    return this.#navigationReplies.shift() ?? true;
  }
  async saveTask(): Promise<boolean> {
    return this.#reply(['saveTask']);
  }
  async changeTask(taskId: TaskId, command: TaskCommand): Promise<boolean> {
    return this.#reply(['changeTask', taskId, command]);
  }
  /** Puts the target at the position, also outside of the area. All other values stay as they are. */
  async previewTarget(_: TaskId, id: number, position: LatLon): Promise<TargetPreview> {
    let store = new NavigationStore();
    for (let topic of this.#snapshots.values()) store.apply(topic);
    let { points, target } = store.task;
    let { taskValues, navigation } = store.published;
    let index = points.findIndex((point) => point.id === id);
    let isNext = navigation?.target.type === 'task' && target === id;
    let manualTargets = [...new Set([...taskValues.manualTargets, id])];
    return {
      taskValues: { ...taskValues, route: taskValues.route.with(index, position), manualTargets },
      navigation: isNext ? { ...navigation!, position } : navigation,
    };
  }
  async openTask(taskId: TaskId): Promise<boolean> {
    return this.#reply(['openTask', taskId]);
  }
  async openNewTask(): Promise<boolean> {
    return this.#reply(['openNewTask']);
  }
  async copyTask(taskId: TaskId): Promise<boolean> {
    return this.#reply(['copyTask', taskId]);
  }

  async copyTaskAtTakeoff(): Promise<boolean> {
    return this.#reply(['copyTaskAtTakeoff']);
  }
  async removeTask(taskId: TaskId): Promise<boolean> {
    return this.#reply(['removeTask', taskId]);
  }
  async undoTaskRemoval(taskId: TaskId): Promise<boolean> {
    return this.#reply(['undoTaskRemoval', taskId]);
  }
  async renameTask(taskId: TaskId, name: TaskName | null): Promise<boolean> {
    return this.#reply(['renameTask', taskId, name]);
  }
  async pinTarget(target: NavigationTarget): Promise<boolean> {
    return this.#reply(['pinTarget', target]);
  }
  async unpinTarget(id: number): Promise<boolean> {
    return this.#reply(['unpinTarget', id]);
  }
  async setNavigationTarget(target: NavigationTarget | null): Promise<boolean> {
    return this.#reply(['setNavigationTarget', target]);
  }

  #positionInspection: PositionInspection = { terrainElevationMeters: null, glide: null };

  /** Returns the inspection that `setPositionInspection()` set, for every position. */
  async inspectPosition(): Promise<PositionInspection> {
    return this.#positionInspection;
  }

  setPositionInspection(inspection: PositionInspection): void {
    this.#positionInspection = inspection;
  }

  #weglideGlider: WeglideGlider | null = null;

  /** Returns the glider that `setWeglideGlider()` set, for every radio ID and position. */
  async loadWeglideGlider(): Promise<WeglideGlider | null> {
    return this.#weglideGlider;
  }

  setWeglideGlider(glider: WeglideGlider | null): void {
    this.#weglideGlider = glider;
  }

  #weglideFlightTrack: WeglideFlightTrack | null = null;

  /** Returns the track that `setWeglideFlightTrack()` set, for every radio ID. */
  async loadWeglideFlightTrack(): Promise<WeglideFlightTrack | null> {
    return this.#weglideFlightTrack;
  }

  setWeglideFlightTrack(track: WeglideFlightTrack | null): void {
    this.#weglideFlightTrack = track;
  }

  async storedWeglideFlightTrack(): Promise<StoredFlightTrack | null> {
    return null;
  }

  /** Returns the path, so a test or a story sets a data URL as the picture of the pilot. */
  async loadWeglidePicture(path: string): Promise<string> {
    return path;
  }

  #nearbyFeatures: NearbyFeatures = { airspaces: [], waypoints: [] };

  /** Returns the features that `setNearbyFeatures()` set, for every position and radius. */
  async nearbyFeatures(): Promise<NearbyFeatures> {
    return this.#nearbyFeatures;
  }

  /** Sets the given kinds of features and keeps the others. */
  setNearbyFeatures(features: Partial<NearbyFeatures>): void {
    this.#nearbyFeatures = { ...this.#nearbyFeatures, ...features };
  }

  #airspaceDistance: AirspaceDistance | null = null;

  /** Returns the distance that `setAirspaceDistance()` set, for every airspace and position. */
  async airspaceDistance(): Promise<AirspaceDistance | null> {
    return this.#airspaceDistance;
  }

  setAirspaceDistance(distance: AirspaceDistance | null): void {
    this.#airspaceDistance = distance;
  }

  #basemaps: BasemapStatus = { generation: 0, sources: [] };
  #basemapListeners = new Set<(status: BasemapStatus) => void>();

  #enrouteCatalog: EnrouteCatalogStatus = { cached: null, refreshing: false, error: false };
  #enrouteCatalogListeners = new Set<(status: EnrouteCatalogStatus) => void>();

  #enrouteDownloads: EnrouteDownloadStatus[] = [];
  #enrouteDownloadsListeners = new Set<(status: EnrouteDownloadStatus[]) => void>();

  readonly weatherLayers = { satellite: new FakeWeatherLayer(), rain: new FakeWeatherLayer() };
  #terrain: TerrainStatus = { generation: 0, sources: [] };
  #terrainListeners = new Set<(status: TerrainStatus) => void>();

  #debugRecordingStatus: DebugRecordingStatus = { activeFile: null, lastError: null };
  #debugRecordingListeners = new Set<(status: DebugRecordingStatus) => void>();
  #debugRecordings: DebugRecordingFile[] = [];
  /** The names of the debug recordings that were shared, in order. */
  readonly sharedDebugRecordings: string[] = [];
  #logFiles: LogFile[] = [];
  readonly sharedLogFiles: string[] = [];

  #ognStatus: OgnStatus = { state: { type: 'waiting' }, lastSuccess: null };
  #ognStatusListeners = new Set<(status: OgnStatus) => void>();

  #igcLogStatus: IgcLogStatus = { openLog: null, writeFailed: false, missingKey: null };
  #igcLogListeners = new Set<(status: IgcLogStatus) => void>();
  #igcLogs: StoredIgcLog[] = [];
  readonly igcLogCommands: IgcLogCommand[] = [];

  #arrivalListeners = new Set<(update: ArrivalUpdate) => void>();
  #listeners = new Set<TopicListener>();
  #snapshots = new Map<Topic['topic'], Topic>();
  #bondedBluetoothDevices: BondedBluetoothDevices;
  #internalGpsStatus: InternalGpsStatus | null = null;
  #microphoneAccess: boolean | null = null;
  /** The answer of the pilot to the next `requestMicrophoneAccess()` calls. */
  microphoneAnswer = true;
  #flightRecording: TrailSample[] = [];

  constructor(options: FakeClientOptions = {}) {
    this.#bondedBluetoothDevices = options.bondedBluetoothDevices ?? { status: 'unsupported' };
    this.developerModeAlwaysOn = options.developerModeAlwaysOn ?? false;
    let start: StartValues = {
      instruments: EMPTY_INSTRUMENTS,
      trail: null,
      navigation: null,
      recentTargets: [],
      task: publishedTaskFixture(),
      otherTasks: [],
      taskSaveFailed: false,
      taskValues: taskValuesFixture(),
      detectedStart: null,
      flightBoundaryQuestion: null,
      pinnedTargets: [],
      trailEngineRuns: [],
      removedEngineRuns: [],
      contest: null,
      flightState: null,
      replay: null,
      settings: { ...defaultSettings(), developerMode: this.developerModeAlwaysOn },
      aircraft: aircraftFixture(),
      pilots: pilotsFixture(),
      trafficRecords: {},
      glidePerformance: glidePerformanceFixture(),
      load: loadFixture(),
      qnh: 1013,
      externalDevices: [],
      airspace: { generation: 0, sources: [] },
      waypoints: { generation: 0, sources: [] },
    };
    for (let [topic, value] of Object.entries(start)) this.emit({ topic, value } as Topic);
  }

  subscribeBasemaps(onUpdate: (status: BasemapStatus) => void): BasemapSubscription {
    return subscribeStatus(this.#basemaps, this.#basemapListeners, onUpdate);
  }

  emitBasemaps(status: BasemapStatus): void {
    this.#basemaps = status;
    for (let listener of this.#basemapListeners) listener(status);
  }

  subscribeEnrouteCatalog(
    onUpdate: (status: EnrouteCatalogStatus) => void,
  ): EnrouteCatalogSubscription {
    return subscribeStatus(this.#enrouteCatalog, this.#enrouteCatalogListeners, onUpdate);
  }

  emitEnrouteCatalog(status: EnrouteCatalogStatus): void {
    this.#enrouteCatalog = status;
    for (let listener of this.#enrouteCatalogListeners) listener(status);
  }

  subscribeEnrouteDownloads(
    onUpdate: (status: EnrouteDownloadStatus[]) => void,
  ): EnrouteDownloadSubscription {
    return subscribeStatus(this.#enrouteDownloads, this.#enrouteDownloadsListeners, onUpdate);
  }

  emitEnrouteDownloads(status: EnrouteDownloadStatus[]): void {
    this.#enrouteDownloads = status;
    for (let listener of this.#enrouteDownloadsListeners) listener(status);
  }

  /** Tests and stories supply queue outcomes through emitEnrouteDownloads(). */
  async downloadEnrouteFiles(): Promise<void> {}

  /** Tests and stories supply cancellation outcomes through emitEnrouteDownloads(). */
  async cancelEnrouteDownload(): Promise<void> {}

  async getEnrouteBasemapUpdates(): Promise<string[]> {
    return [];
  }

  async getEnrouteTerrainUpdates(): Promise<string[]> {
    return [];
  }

  async getBasemapFileDetails(): Promise<ManagedFileDetails> {
    throw new Error('Installed file metadata is unavailable in the preview');
  }

  async getTerrainFileDetails(): Promise<ManagedFileDetails> {
    throw new Error('Installed file metadata is unavailable in the preview');
  }

  /** Tests and stories supply refresh outcomes through emitEnrouteCatalog(). */
  async refreshEnrouteCatalog(): Promise<void> {}

  subscribeTerrain(onUpdate: (status: TerrainStatus) => void): TerrainSubscription {
    return subscribeStatus(this.#terrain, this.#terrainListeners, onUpdate);
  }

  emitTerrain(status: TerrainStatus): void {
    this.#terrain = status;
    for (let listener of this.#terrainListeners) listener(status);
  }

  async setBasemapEnabled(sourceName: string, enabled: boolean): Promise<void> {
    let source = this.#basemaps.sources.find((source) => source.sourceName === sourceName);
    if (!source) throw new Error('Basemap file is not installed');
    this.emitBasemaps({
      generation: this.#basemaps.generation + 1,
      sources: this.#basemaps.sources.map((source) =>
        source.sourceName === sourceName
          ? { ...source, type: enabled ? 'active' : 'disabled' }
          : source,
      ),
    });
  }

  async setTerrainEnabled(sourceName: string, enabled: boolean): Promise<void> {
    let source = this.#terrain.sources.find((source) => source.sourceName === sourceName);
    if (!source) throw new Error('Terrain file is not installed');
    this.emitTerrain({
      generation: this.#terrain.generation + 1,
      sources: this.#terrain.sources.map((source) =>
        source.sourceName === sourceName
          ? { ...source, type: enabled ? 'active' : 'disabled' }
          : source,
      ),
    });
  }

  async removeBasemap(sourceName: string): Promise<void> {
    this.emitBasemaps({
      generation: this.#basemaps.generation + 1,
      sources: this.#basemaps.sources.filter((source) => source.sourceName !== sourceName),
    });
  }

  async removeTerrain(sourceName: string): Promise<void> {
    this.emitTerrain({
      generation: this.#terrain.generation + 1,
      sources: this.#terrain.sources.filter((source) => source.sourceName !== sourceName),
    });
  }

  async setTrafficViewport(): Promise<void> {}

  subscribeWeatherLayer(
    layer: WeatherLayer,
    onUpdate: (status: WeatherLayerStatus) => void,
  ): WeatherLayerSubscription {
    return this.weatherLayers[layer].subscribe(onUpdate);
  }

  async setWeatherViewport(layer: WeatherLayer, viewport: WeatherViewport | null): Promise<void> {
    this.weatherLayers[layer].viewport = viewport;
    if (!viewport) this.weatherLayers[layer].selected = null;
  }

  async selectWeatherImage(layer: WeatherLayer, unixMilliseconds: number | null): Promise<void> {
    this.weatherLayers[layer].selected = unixMilliseconds;
  }

  subscribeArrivals(
    _bounds: MapViewport,
    onUpdate: (update: ArrivalUpdate) => void,
  ): ArrivalSubscription {
    this.#arrivalListeners.add(onUpdate);
    return {
      async updateViewport() {},
      close: async () => {
        this.#arrivalListeners.delete(onUpdate);
      },
    };
  }

  /** Supplies a prepared arrival resource for browser development and tests. */
  emitArrivals(update: ArrivalUpdate): void {
    for (let listener of this.#arrivalListeners) listener(update);
  }

  /** Records the call. Tests supply the result through `replayOpening`. */
  openReplay(onReading: (fileName: string) => void): Promise<boolean> {
    this.replayCommands.push(['openReplay']);
    return new Promise((resolve, reject) => {
      this.replayOpening = { onReading, resolve, reject };
    });
  }

  /** Records the call. Tests supply the result through `replayOpening`. */
  replayDebugRecording(name: string): Promise<boolean> {
    this.replayCommands.push(['replayDebugRecording', name]);
    return new Promise((resolve, reject) => {
      this.replayOpening = { onReading: () => {}, resolve, reject };
    });
  }

  /** Records the call. Tests supply the result through `replayOpening`. */
  replayIgcLog(name: string): Promise<boolean> {
    this.replayCommands.push(['replayIgcLog', name]);
    return new Promise((resolve, reject) => {
      this.replayOpening = { onReading: () => {}, resolve, reject };
    });
  }

  async cancelReplay(): Promise<void> {
    this.replayCommands.push(['cancelReplay']);
    this.replayOpening?.resolve(false);
  }

  async setReplayPlaying(playing: boolean): Promise<void> {
    this.replayCommands.push(['setReplayPlaying', playing]);
  }

  async stepReplay(): Promise<void> {
    this.replayCommands.push(['stepReplay']);
  }

  async setReplaySpeed(speed: number): Promise<void> {
    this.replayCommands.push(['setReplaySpeed', speed]);
  }

  async seekReplay(unixMilliseconds: number): Promise<void> {
    this.replayCommands.push(['seekReplay', unixMilliseconds]);
  }

  async getReplayProfile(): Promise<ReplayProfile> {
    return this.replayProfile;
  }

  async stopReplay(): Promise<void> {
    this.replayCommands.push(['stopReplay']);
  }

  async selectDataFile(): Promise<SelectedDataFile | null> {
    return null;
  }

  async importDataFile(): Promise<SelectedDataFile> {
    throw new Error('No selected data file');
  }

  async discardDataFile(): Promise<void> {}

  async removeWaypoints(sourceName: string): Promise<void> {
    this.dataFileCommands.push(['removeWaypoints', sourceName]);
  }

  async setWaypointsEnabled(sourceName: string, enabled: boolean): Promise<void> {
    this.dataFileCommands.push(['setWaypointsEnabled', sourceName, enabled]);
  }

  async setAirspaceEnabled(sourceName: string, enabled: boolean): Promise<void> {
    this.dataFileCommands.push(['setAirspaceEnabled', sourceName, enabled]);
  }

  async removeAirspace(sourceName: string): Promise<void> {
    this.dataFileCommands.push(['removeAirspace', sourceName]);
  }

  subscribeDebugRecordingStatus(
    onUpdate: (status: DebugRecordingStatus) => void,
  ): DebugRecordingSubscription {
    return subscribeStatus(this.#debugRecordingStatus, this.#debugRecordingListeners, onUpdate);
  }

  async setDebugAudio(mode: AudioMode): Promise<void> {
    let { activeFile, audio } = this.#debugRecordingStatus;
    if (!audio) throw new Error('No microphone');
    this.emitDebugRecordingStatus({
      ...this.#debugRecordingStatus,
      audio: {
        ...audio,
        mode,
        state: activeFile && mode === 'on' ? 'recording' : null,
      },
    });
  }

  emitDebugRecordingStatus(status: DebugRecordingStatus): void {
    this.#debugRecordingStatus = status;
    for (let listener of this.#debugRecordingListeners) listener(status);
  }

  /** Replaces the debug recordings that `listDebugRecordings()` returns. */
  setDebugRecordings(recordings: DebugRecordingFile[]): void {
    this.#debugRecordings = [...recordings];
  }

  async listDebugRecordings(): Promise<DebugRecordingFile[]> {
    return [...this.#debugRecordings];
  }

  async deleteDebugRecording(name: string): Promise<void> {
    if (!this.#debugRecordings.some((recording) => recording.name === name)) {
      throw new Error('Debug recording does not exist');
    }
    this.#debugRecordings = this.#debugRecordings.filter((recording) => recording.name !== name);
  }

  async shareDebugRecording(name: string): Promise<void> {
    this.sharedDebugRecordings.push(name);
  }

  subscribeOgnStatus(onUpdate: (status: OgnStatus) => void): OgnStatusSubscription {
    return subscribeStatus(this.#ognStatus, this.#ognStatusListeners, onUpdate);
  }

  emitOgnStatus(status: OgnStatus): void {
    this.#ognStatus = status;
    for (let listener of this.#ognStatusListeners) listener(status);
  }

  subscribeIgcLogStatus(onUpdate: (status: IgcLogStatus) => void): IgcLogSubscription {
    return subscribeStatus(this.#igcLogStatus, this.#igcLogListeners, onUpdate);
  }

  emitIgcLogStatus(status: IgcLogStatus): void {
    this.#igcLogStatus = status;
    for (let listener of this.#igcLogListeners) listener(status);
  }

  /** Replaces the logs that `listIgcLogs()` returns. */
  setIgcLogs(logs: StoredIgcLog[]): void {
    this.#igcLogs = [...logs];
  }

  async listIgcLogs(): Promise<StoredIgcLog[]> {
    return [...this.#igcLogs];
  }

  async stopIgcLog(): Promise<void> {
    this.igcLogCommands.push(['stopIgcLog']);
  }

  async deleteIgcLog(name: string): Promise<void> {
    this.#igcLogs = this.#igcLogs.filter((log) => log.name !== name);
  }

  async shareIgcLog(name: string): Promise<void> {
    this.igcLogCommands.push(['shareIgcLog', name]);
  }

  /** Replaces the log files that `listLogFiles()` returns. */
  setLogFiles(files: LogFile[]): void {
    this.#logFiles = [...files];
  }

  async listLogFiles(): Promise<LogFile[]> {
    return [...this.#logFiles];
  }

  async shareLogFile(name: string): Promise<void> {
    this.sharedLogFiles.push(name);
  }

  async quit(): Promise<void> {}

  subscribe(onTopics: TopicListener): () => void {
    this.#listeners.add(onTopics);
    let traffic: Topic = { topic: 'traffic', value: { type: 'snapshot', value: [] } };
    onTopics([...this.#snapshots.values(), traffic], 'mode');

    return () => {
      this.#listeners.delete(onTopics);
    };
  }

  async getTrail(since: number): Promise<TrailSample[]> {
    return this.#flightRecording.filter((sample) => sample.unixMilliseconds >= since);
  }

  /** Returns a path on the page's own server, which a test can intercept. */
  waypointImageUrl(waypointId: string, index: number, size: number): string {
    return `/waypoint-images/${waypointId}/${index}?size=${size}`;
  }

  /**
   * Replaces the samples that `getTrail()` serves. The fake client does not
   * record the samples of emitted `trail` topics.
   */
  setFlightRecording(samples: TrailSample[]): void {
    this.#flightRecording = samples;
  }

  /** Replies with the ID that the core assigns to the first device. */
  async addExternalDevice(spec: ConnectionSpec): Promise<ExternalDeviceId> {
    this.externalDeviceCommands.push(['addExternalDevice', spec]);
    return 1;
  }

  async isDeveloperModeAlwaysOn(): Promise<boolean> {
    return this.developerModeAlwaysOn;
  }

  async getBondedBluetoothDevices(): Promise<BondedBluetoothDevices> {
    return this.#bondedBluetoothDevices;
  }

  /** Sets the result of the next `getBondedBluetoothDevices()` calls. */
  setBondedBluetoothDevices(devices: BondedBluetoothDevices): void {
    this.#bondedBluetoothDevices = devices;
  }

  async getInternalGpsStatus(): Promise<InternalGpsStatus | null> {
    return this.#internalGpsStatus;
  }

  /** Sets the result of the next `getInternalGpsStatus()` calls. */
  setInternalGpsStatus(status: InternalGpsStatus | null): void {
    this.#internalGpsStatus = status;
  }

  async getMicrophoneAccess(): Promise<boolean | null> {
    return this.#microphoneAccess;
  }

  async requestMicrophoneAccess(): Promise<void> {
    this.#microphoneAccess = this.microphoneAnswer;
  }

  async editExternalDevice(deviceId: ExternalDeviceId, spec: ConnectionSpec): Promise<void> {
    this.externalDeviceCommands.push(['editExternalDevice', deviceId, spec]);
  }

  async setExternalDeviceEnabled(deviceId: ExternalDeviceId, enabled: boolean): Promise<void> {
    this.externalDeviceCommands.push(['setExternalDeviceEnabled', deviceId, enabled]);
  }

  async deleteExternalDevice(deviceId: ExternalDeviceId): Promise<void> {
    this.externalDeviceCommands.push(['deleteExternalDevice', deviceId]);
  }

  async changeSetting(change: ChangeSetting): Promise<void> {
    this.settingsCommands.push(['changeSetting', change]);
  }

  async setAutomaticLocale(): Promise<void> {}

  async getAircraftPresets(): Promise<AircraftPresetFamily[]> {
    return presetFamiliesFixture();
  }

  #aircraftSuggestions = suggestionsFixture();

  /** Returns the suggestions that `setAircraftSuggestions()` set, for every registration. */
  async suggestAircraft(): Promise<AircraftSuggestions> {
    return this.#aircraftSuggestions;
  }

  setAircraftSuggestions(suggestions: AircraftSuggestions): void {
    this.#aircraftSuggestions = suggestions;
  }

  async addAircraft(aircraft: NewAircraft): Promise<AircraftId> {
    this.settingsCommands.push(['addAircraft', aircraft]);
    return '00000000-0000-4000-8000-000000000099';
  }

  async addAircraftConfiguration(
    aircraftId: AircraftId,
    name: string,
    source: AircraftConfigurationSource,
  ): Promise<AircraftConfigurationId> {
    this.settingsCommands.push(['addAircraftConfiguration', aircraftId, name, source]);
    return '00000000-0000-4000-8000-000000000098';
  }

  async selectAircraft(
    aircraftId: AircraftId,
    configurationId: AircraftConfigurationId,
  ): Promise<void> {
    this.settingsCommands.push(['selectAircraft', aircraftId, configurationId]);
  }

  async changeAircraft(aircraftId: AircraftId, change: AircraftChange): Promise<void> {
    this.settingsCommands.push(['changeAircraft', aircraftId, change]);
  }

  async previewPolar(polar: PolarValues): Promise<PolarPreview> {
    return previewPolarFixture(polar);
  }

  async calculateVneTable(vne: Vne, altitudesMeters: number[]): Promise<VneLimit[]> {
    return calculateVneTableFixture(vne, altitudesMeters);
  }

  async changePilot(pilotId: PilotId, change: PilotChange): Promise<void> {
    this.settingsCommands.push(['changePilot', pilotId, change]);
  }

  async setBuddyColor(radioId: RadioId, color: BuddyColor | null): Promise<void> {
    this.settingsCommands.push(['setBuddyColor', radioId, color]);
  }

  async setEnteredValues(radioId: RadioId, values: EnteredValues): Promise<void> {
    this.settingsCommands.push(['setEnteredValues', radioId, values]);
  }

  async removeAircraft(aircraftId: AircraftId): Promise<void> {
    this.settingsCommands.push(['removeAircraft', aircraftId]);
  }

  async removeAircraftConfiguration(
    aircraftId: AircraftId,
    configurationId: AircraftConfigurationId,
  ): Promise<void> {
    this.settingsCommands.push(['removeAircraftConfiguration', aircraftId, configurationId]);
  }

  async setMacCready(macCready: number): Promise<void> {
    this.settingsCommands.push(['setMacCready', macCready]);
  }

  async useAutomaticMacCready(): Promise<void> {
    this.settingsCommands.push(['useAutomaticMacCready']);
  }

  async setBugs(bugs: number): Promise<void> {
    this.settingsCommands.push(['setBugs', bugs]);
  }

  async setWater(total: number, start: Record<string, number>): Promise<void> {
    this.settingsCommands.push(['setWater', total, start]);
  }

  async setTankWater(tank: string, liters: number): Promise<void> {
    this.settingsCommands.push(['setTankWater', tank, liters]);
  }

  async setWaterDump(running: boolean): Promise<void> {
    this.settingsCommands.push(['setWaterDump', running]);
  }

  async changeLoad(aircraftId: AircraftId, change: LoadChange): Promise<void> {
    this.settingsCommands.push(['changeLoad', aircraftId, change]);
  }

  async setQnh(qnh: number): Promise<void> {
    this.settingsCommands.push(['setQnh', qnh]);
  }

  async setEngineRunRemoved(start: number, removed: boolean): Promise<void> {
    this.flightCommands.push(['setEngineRunRemoved', start, removed]);
  }

  async startNewFlight(): Promise<void> {
    this.flightCommands.push(['startNewFlight']);
    this.emit({ topic: 'flightBoundaryQuestion', value: null });
  }

  async continueFlight(): Promise<void> {
    this.flightCommands.push(['continueFlight']);
    this.emit({ topic: 'flightBoundaryQuestion', value: null });
  }

  /**
   * Publishes a topic as though the core had emitted it.
   * New subscribers receive the latest snapshot topics.
   */
  emit(topic: Topic): void {
    if (topic.topic !== 'traffic') this.#snapshots.set(topic.topic, topic);
    for (let listener of this.#listeners) {
      listener([topic], 'topic');
    }
  }

  /** Shows another mode. The topics that `changes` does not contain keep their values. */
  emitMode(changes: Topic[]): void {
    this.#emitState(changes, 'mode');
  }

  /** Ends a seek. The topics that `changes` does not contain keep their values. */
  emitSeek(changes: Topic[]): void {
    this.#emitState(changes, 'seek');
  }

  /** The traffic is empty unless `changes` contains it. */
  #emitState(changes: Topic[], update: 'mode' | 'seek'): void {
    let traffic: Topic = { topic: 'traffic', value: { type: 'snapshot', value: [] } };
    for (let topic of changes) {
      if (topic.topic === 'traffic') traffic = topic;
      else this.#snapshots.set(topic.topic, topic);
    }
    for (let listener of this.#listeners) {
      listener([...this.#snapshots.values(), traffic], update);
    }
  }
}

function subscribeStatus<T>(
  status: T,
  listeners: Set<(status: T) => void>,
  onUpdate: (status: T) => void,
): { close(): Promise<void> } {
  onUpdate(status);
  listeners.add(onUpdate);
  return {
    close: async () => {
      listeners.delete(onUpdate);
    },
  };
}
