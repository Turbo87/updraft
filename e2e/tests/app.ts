import type { Page } from '@playwright/test';
import type { GeoJSONSourceSpecification } from 'maplibre-gl';
import type { AppState } from '#lib/app-state.svelte';
import type {
  AirspaceDistance,
  BasemapStatus,
  LogFile,
  NearbyFeatures,
  PositionInspection,
  TerrainStatus,
  WeglideFlightTrack,
  WeglideGlider,
} from '#lib/client';
import type { BondedBluetoothDevices } from '#lib/client/bonded-bluetooth-devices';
import type {
  DataFileCommand,
  ExternalDeviceCommand,
  FakeClient,
  FlightCommand,
  NavigationCommand,
  ReplayCommand,
  SettingsCommand,
} from '#lib/client/fake';
import type { InternalGpsStatus } from '#lib/client/internal-gps-status';
import type { DerivedWindInstruments } from '#lib/protocol/generated/DerivedWindInstruments';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments';
import type { Navigation } from '#lib/protocol/generated/Navigation';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget';
import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget';
import type { Settings } from '#lib/protocol/generated/Settings';
import type { Topic } from '#lib/protocol/generated/Topic';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate';
import type { TrailSample } from '#lib/protocol/generated/TrailSample';

import { test as base } from '@playwright/test';

import { instrumentsFixture } from '../../frontend/src/lib/instruments.fixture';
import { settingsFixture } from '../../frontend/src/lib/settings.fixture';
import { EMPTY_DERIVED_INSTRUMENTS } from '../../frontend/src/lib/stores/instruments.svelte';

declare global {
  interface Window {
    __updraftApp?: AppState;
    __updraftFake?: FakeClient;
    __updraftTestAirspaceData?: GeoJSONSourceSpecification['data'];
    __updraftTestWaypointData?: GeoJSONSourceSpecification['data'];
    /** The map zooms that a test records. */
    __zooms?: number[];
    /** The radius of the last search for waypoints that a test records, in meters. */
    __waypointRadius?: number;
    /** The latitudes of the requests to WeGlide that a test records. */
    __weglideLatitudes?: number[];
  }
}

export const test = base.extend<{ app: TestApp }>({
  app: async ({ page }, use) => {
    await use(createApp(page));
  },
});

export type TestApp = ReturnType<typeof createApp>;

/** Builds a navigation snapshot without guidance. */
export function targetNavigation(target: NavigationTarget): Navigation {
  return {
    target,
    position:
      'latitudeDegrees' in target
        ? { latitudeDegrees: target.latitudeDegrees, longitudeDegrees: target.longitudeDegrees }
        : null,
    guidance: null,
    arrival: null,
    traffic: null,
  };
}

export function pinnedTarget(id: number, target: NavigationTarget, primary = false): PinnedTarget {
  return { id, primary, navigation: targetNavigation(target) };
}

function createApp(page: Page) {
  return {
    async open(path = '/') {
      await page.goto(`${path}?testMode=1`);
      await page.waitForFunction(() => window.__updraftFake);
    },
    async emitInstruments(gps: GpsInstruments) {
      await this.emit({
        topic: 'instruments',
        value: {
          gps,
          pressureAltitude: null,
          trueAirspeed: null,
          derived: null,
          terrainElevation: null,
          altitudeAgl: null,
          solarPosition: null,
        },
      });
    },
    /** Publishes instruments that have only the wind. */
    async emitWind(wind: DerivedWindInstruments) {
      let derived = { ...EMPTY_DERIVED_INSTRUMENTS, wind };
      await this.emit({ topic: 'instruments', value: instrumentsFixture({ derived }) });
    },
    async emitTraffic(value: TrafficUpdate) {
      await this.emit({ topic: 'traffic', value });
    },
    async setFlightRecording(samples: TrailSample[]) {
      await page.evaluate((samples) => window.__updraftFake!.setFlightRecording(samples), samples);
    },
    async emitBasemaps(value: BasemapStatus) {
      await page.evaluate((value) => window.__updraftFake!.emitBasemaps(value), value);
    },
    async emitTerrain(value: TerrainStatus) {
      await page.evaluate((value) => window.__updraftFake!.emitTerrain(value), value);
    },
    async setPositionInspection(value: PositionInspection) {
      await page.evaluate((value) => window.__updraftFake!.setPositionInspection(value), value);
    },
    async setWeglideGlider(value: WeglideGlider | null) {
      await page.evaluate((value) => window.__updraftFake!.setWeglideGlider(value), value);
    },
    async setWeglideFlightTrack(value: WeglideFlightTrack | null) {
      await page.evaluate((value) => window.__updraftFake!.setWeglideFlightTrack(value), value);
    },
    async setNearbyFeatures(value: Partial<NearbyFeatures>) {
      await page.evaluate((value) => window.__updraftFake!.setNearbyFeatures(value), value);
    },
    async setAirspaceDistance(value: AirspaceDistance | null) {
      await page.evaluate((value) => window.__updraftFake!.setAirspaceDistance(value), value);
    },
    async setBondedBluetoothDevices(value: BondedBluetoothDevices) {
      await page.evaluate((value) => window.__updraftFake!.setBondedBluetoothDevices(value), value);
    },
    async setInternalGpsStatus(value: InternalGpsStatus | null) {
      await page.evaluate((value) => window.__updraftFake!.setInternalGpsStatus(value), value);
    },
    async emitNavigation(target: NavigationTarget | null) {
      await this.emit({ topic: 'navigation', value: target && targetNavigation(target) });
    },
    async emitPins(value: PinnedTarget[]) {
      await this.emit({ topic: 'pinnedTargets', value });
    },
    async emitDeveloperMode(developerMode: boolean) {
      await this.emitSettings({ developerMode });
    },
    /** Publishes the default settings with `overrides`. */
    async emitSettings(overrides: Partial<Settings>) {
      await this.emit({ topic: 'settings', value: settingsFixture(overrides) });
    },
    /** Turns on developer mode and opens the Debug recordings page from the Main Menu. */
    async openDebugRecordings() {
      await this.open('/menu');
      await this.emitDeveloperMode(true);
      await page.getByRole('link', { name: 'Developer' }).click();
      await page.getByRole('link', { name: 'Debug recordings' }).click();
    },
    /** Turns on developer mode and opens the Log files page with `files` from the Main Menu. */
    async openLogFiles(files: LogFile[]) {
      await this.open('/menu');
      await this.emitDeveloperMode(true);
      await page.evaluate((files) => window.__updraftFake!.setLogFiles(files), files);
      await page.getByRole('link', { name: 'Developer' }).click();
      await page.getByRole('link', { name: 'Log files' }).click();
    },
    settingsCommands(): Promise<SettingsCommand[]> {
      return page.evaluate(() => window.__updraftFake!.settingsCommands);
    },
    externalDeviceCommands(): Promise<ExternalDeviceCommand[]> {
      return page.evaluate(() => window.__updraftFake!.externalDeviceCommands);
    },
    dataFileCommands(): Promise<DataFileCommand[]> {
      return page.evaluate(() => window.__updraftFake!.dataFileCommands);
    },
    flightCommands(): Promise<FlightCommand[]> {
      return page.evaluate(() => window.__updraftFake!.flightCommands);
    },
    navigationCommands(): Promise<NavigationCommand[]> {
      return page.evaluate(() => window.__updraftFake!.navigationCommands);
    },
    replayCommands(): Promise<ReplayCommand[]> {
      return page.evaluate(() => window.__updraftFake!.replayCommands);
    },
    async queueNavigationReplies(...replies: boolean[]) {
      await page.evaluate(
        (replies) => window.__updraftFake!.queueNavigationReplies(...replies),
        replies,
      );
    },
    async emitMode(topics: Topic[]) {
      await page.evaluate((topics) => window.__updraftFake!.emitMode(topics), topics);
    },
    async emitSeek(topics: Topic[]) {
      await page.evaluate((topics) => window.__updraftFake!.emitSeek(topics), topics);
    },
    async emit(topic: Topic) {
      await page.evaluate((topic) => {
        window.__updraftFake!.emit(topic);
      }, topic);
    },
  };
}

export const RECORDING_START = 1_767_268_800_000;

export function trailSample(seconds: number): TrailSample {
  return {
    unixMilliseconds: RECORDING_START + seconds * 1_000,
    position: { latitudeDegrees: 50.823 + seconds / 1_000, longitudeDegrees: 6.186 },
    altitudeMslMeters: 1_000,
    altitudeAglMeters: 800,
    varioMetersPerSecond: 1,
    verticalSpeedMetersPerSecond: 0.5,
    nettoMetersPerSecond: 1,
    relativeVarioMetersPerSecond: 1,
    estimatedNettoMetersPerSecond: 1,
    estimatedRelativeVarioMetersPerSecond: 1,
  };
}
