import type { DebugRecordingStatus, TopicListener, UpdraftClient } from '#lib/client/index.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

import { applyLocaleSetting, automaticLocale } from '#lib/i18n.svelte.js';
import { MapState } from '#lib/map-state.svelte.js';
import { AircraftStore } from '#lib/stores/aircraft.svelte.js';
import { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import { BasemapsStore } from '#lib/stores/basemaps.svelte.js';
import { DataActivation } from '#lib/stores/data-activation.svelte.js';
import { EngineRunPromptStore } from '#lib/stores/engine-run-prompt.svelte.js';
import { EnrouteCatalogStore } from '#lib/stores/enroute-catalog.svelte.js';
import { EnrouteDownloadsStore } from '#lib/stores/enroute-downloads.svelte.js';
import { ExternalDevicesStore } from '#lib/stores/external-devices.svelte.js';
import { FlightBoundaryQuestionStore } from '#lib/stores/flight-boundary-question.svelte.js';
import { GlidePerformanceStore } from '#lib/stores/glide-performance.svelte.js';
import { InstrumentsStore } from '#lib/stores/instruments.svelte.js';
import { LoadStore } from '#lib/stores/load.svelte.js';
import { NavigationStore } from '#lib/stores/navigation.svelte.js';
import { PilotsStore } from '#lib/stores/pilots.svelte.js';
import { QnhStore } from '#lib/stores/qnh.svelte.js';
import { ReachedPointStore } from '#lib/stores/reached-point.svelte.js';
import { ReplayStore } from '#lib/stores/replay.svelte.js';
import { SettingsStore } from '#lib/stores/settings.svelte.js';
import { TaskEditor } from '#lib/stores/task-editor.svelte.js';
import { TerrainStore } from '#lib/stores/terrain.svelte.js';
import { TrafficRecordsStore } from '#lib/stores/traffic-records.svelte.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { TrailStore } from '#lib/stores/trail.svelte.js';
import { WaypointsStore } from '#lib/stores/waypoints.svelte.js';

type Subscription = { close(): Promise<void> };

/** Holds the state that all pages share, and updates it from the client. */
export class AppState {
  readonly client: UpdraftClient;

  readonly aircraft = new AircraftStore();
  readonly airspace = new AirspaceStore();
  readonly basemaps = new BasemapsStore();
  readonly engineRunPrompt = new EngineRunPromptStore();
  readonly enrouteCatalog = new EnrouteCatalogStore();
  readonly enrouteDownloads = new EnrouteDownloadsStore();
  readonly externalDevices = new ExternalDevicesStore();
  readonly flightBoundaryQuestion = new FlightBoundaryQuestionStore();
  readonly glidePerformance = new GlidePerformanceStore();
  readonly instruments = new InstrumentsStore();
  readonly load = new LoadStore();
  readonly mapState = new MapState();
  readonly navigation = new NavigationStore();
  readonly pilots = new PilotsStore();
  readonly qnh = new QnhStore();
  readonly reachedPoint = new ReachedPointStore();
  readonly settings = new SettingsStore();
  readonly terrain = new TerrainStore();
  readonly traffic = new TrafficStore();
  readonly trafficRecords = new TrafficRecordsStore();
  readonly waypoints = new WaypointsStore();
  readonly dataActivation: DataActivation;
  readonly replay: ReplayStore;
  readonly taskEditor: TaskEditor;
  readonly trail: TrailStore;

  debugRecording = $state.raw<DebugRecordingStatus>({ activeFile: null, lastError: null });

  /** Counts the modes that this page has shown, from 0 before the first topics. */
  modeNumber = $state(0);

  constructor(client: UpdraftClient) {
    this.client = client;
    this.dataActivation = new DataActivation(
      client,
      this.airspace,
      this.waypoints,
      this.basemaps,
      this.terrain,
    );
    this.replay = new ReplayStore(client);
    this.taskEditor = new TaskEditor(client, this.navigation);
    this.trail = new TrailStore(client);
  }

  /**
   * Subscribes to all updates of the client, and returns a function that ends the subscriptions. This
   * also reports the locale of the page.
   *
   * `showFlightView` runs when a replay replaces another mode. It does not run for a replay that was
   * open before the page loaded, so that the page stays.
   */
  connect(showFlightView: () => void): () => void {
    let { basemaps, client, dataActivation, enrouteCatalog, enrouteDownloads, terrain } = this;

    client.setAutomaticLocale(automaticLocale).catch((error: unknown) => {
      console.warn('Could not report the locale of the page', error);
    });

    let disconnect = [
      closeFunction(
        'debug recording status',
        client.subscribeDebugRecordingStatus(
          (status) => (this.debugRecording = status),
          (error) => console.warn('Could not subscribe to the debug recording status', error),
        ),
      ),
      enrouteCatalog.watchUpdates(client, basemaps, terrain),
      client.subscribe((topics, update) => this.#applyUpdate(topics, update, showFlightView)),
      closeFunction(
        'basemap',
        client.subscribeBasemaps(
          (status) => {
            basemaps.current = status;
            dataActivation.apply({ topic: 'basemap', value: status });
          },
          () => (basemaps.error = true),
        ),
      ),
      closeFunction(
        'terrain',
        client.subscribeTerrain(
          (status) => {
            terrain.current = status;
            dataActivation.apply({ topic: 'terrain', value: status });
          },
          () => (terrain.error = true),
        ),
      ),
      closeFunction(
        'Enroute catalog',
        client.subscribeEnrouteCatalog(
          (status) => (enrouteCatalog.current = status),
          () => (enrouteCatalog.error = true),
        ),
      ),
      closeFunction(
        'Enroute download',
        client.subscribeEnrouteDownloads(
          (status) => (enrouteDownloads.current = status),
          () => (enrouteDownloads.error = true),
        ),
      ),
    ];

    return () => disconnect.forEach((close) => close());
  }

  #applyUpdate(
    topics: Topic[],
    update: Parameters<TopicListener>[1],
    showFlightView: () => void,
  ): void {
    let newMode = update === 'mode';
    if (update !== 'topic') {
      this.trail.clear();
      this.traffic.clearHistory();
      this.reachedPoint.clear();
      this.engineRunPrompt.clear();
    }
    if (newMode) {
      if (this.modeNumber > 0) this.mapState.startFollow();
      this.modeNumber++;
      let replay = topics.some((topic) => topic.topic === 'replay' && topic.value !== null);
      this.taskEditor.changeMode({ replay });
    }
    for (let topic of topics) this.#applyTopic(topic);
    if (newMode) void this.replay.loadProfile();
    if (newMode && this.modeNumber > 1 && this.replay.current) showFlightView();
  }

  #applyTopic(topic: Topic): void {
    this.externalDevices.apply(topic);
    this.instruments.apply(topic);
    this.airspace.apply(topic);
    this.waypoints.apply(topic);
    // This reads the airspace and waypoint stores, so they need the topic first.
    this.dataActivation.apply(topic);
    this.settings.apply(topic);
    this.aircraft.apply(topic);
    this.pilots.apply(topic);
    this.glidePerformance.apply(topic);
    this.load.apply(topic);
    this.qnh.apply(topic);
    this.replay.apply(topic);
    this.traffic.apply(topic);
    this.trafficRecords.apply(topic);
    this.trail.apply(topic);
    this.navigation.apply(topic);
    this.reachedPoint.apply(topic);
    this.engineRunPrompt.apply(topic);
    // This reads the navigation store, so it needs the topic first.
    this.taskEditor.apply(topic);
    this.flightBoundaryQuestion.apply(topic);
    if (topic.topic === 'settings') applyLocaleSetting(topic.value.locale);
  }
}

/** Returns a function that closes `subscription` and logs a failure with its `name`. */
function closeFunction(name: string, subscription: Subscription): () => void {
  return () => {
    subscription.close().catch((error: unknown) => {
      console.warn(`Could not close the ${name} subscription`, error);
    });
  };
}
