import type * as GeoJSON from 'geojson';
import type {
  ErrorEvent,
  ExpressionSpecification,
  GeoJSONSource,
  GeoJSONSourceDiff,
  Subscription,
} from 'maplibre-gl';
import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficDelta } from '#lib/protocol/generated/TrafficDelta.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';
import type { VerticalSpeedUnit } from '#lib/protocol/generated/VerticalSpeedUnit.js';

import { createExpression } from '@maplibre/maplibre-gl-style-spec';

import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { formatSigned } from '#lib/quantity.js';
import { convertAltitude, convertVerticalSpeed } from '#lib/units.js';
import { FONT_BOLD } from './basemap-style';
import {
  COLOR_AMBER_500,
  COLOR_INDIGO_700,
  COLOR_RED_600,
  COLOR_SKY_500,
  COLOR_SLATE_600,
  COLOR_SLATE_900,
} from './colors.generated';

type TrafficGeoJSONSource = Pick<GeoJSONSource, 'setData' | 'updateData'> & {
  on(type: 'error', listener: (event: ErrorEvent) => void): Subscription;
};

export type TrafficFeatureProperties = {
  id: string;
  trafficType: TrafficType;
  alarmLevel: TrafficAlarmLevel;
  stale: boolean;
  trackDegrees: number | null;
  /** The parts of the label. Each part is empty without a value. */
  name: string;
  altitude: string;
  climb: string;
  /** The climb for the color of the `climb` text. */
  climbMetersPerSecond: number | null;
};

/** The settings that select the values and the units of a traffic label. */
export type TrafficLabelOptions = {
  altitudeUnit: AltitudeUnit;
  verticalSpeedUnit: VerticalSpeedUnit;
  climbAverageMethod: ClimbAverageMethod;
  /** The ownship for the relative altitude. `null` without a position or an MSL altitude. */
  ownship: { position: LatLon; altitudeMeters: number } | null;
  /** Targets closer to the ownship than this distance show the relative altitude. */
  relativeAltitudeDistance: RelativeAltitudeDistance;
};

/** A climb or sink up to this value is neutral. */
const NEUTRAL_CLIMB_METERS_PER_SECOND = 0.3;

/**
 * The trail uses the same outer colors. The weak values are darker here,
 * because text needs more contrast than a line.
 */
const CLIMB_COLOR: ExpressionSpecification = [
  'let',
  'climb',
  ['number', ['get', 'climbMetersPerSecond'], 0],
  [
    'case',
    ['<=', ['abs', ['var', 'climb']], NEUTRAL_CLIMB_METERS_PER_SECOND],
    ['to-color', COLOR_SLATE_600],
    [
      'interpolate-lab',
      ['linear'],
      ['var', 'climb'],
      -5,
      COLOR_INDIGO_700,
      -NEUTRAL_CLIMB_METERS_PER_SECOND,
      COLOR_SKY_500,
      NEUTRAL_CLIMB_METERS_PER_SECOND,
      COLOR_AMBER_500,
      5,
      COLOR_RED_600,
    ],
  ],
];

const climbColorExpression = createExpression(CLIMB_COLOR, 'climbColor');

/** Returns the CSS color of a climb in m/s. It is the same color as in the map labels. */
export function trafficClimbColor(climbMetersPerSecond: number): string {
  if (climbColorExpression.result === 'error') throw climbColorExpression.value[0];
  return climbColorExpression.value
    .evaluate({ zoom: 0 }, { type: 'Point', properties: { climbMetersPerSecond } })
    .toString();
}

/** One space is too narrow between two parts of a label. */
const PART_GAP = '  ';

/** The zoom levels from which the label shows each part. */
const NAME_MIN_ZOOM = 8;
const ALTITUDE_MIN_ZOOM = 9;
const CLIMB_MIN_ZOOM = 10;

/** The traffic types that can climb in thermals. */
const THERMAL_TRAFFIC_TYPES: TrafficType[] = ['unknown', 'glider', 'hangGlider', 'paraglider'];

/**
 * Gives the average climb of a traffic target with the selected method, in m/s.
 *
 * Only traffic that can climb in thermals has a value. A stale target and a
 * target without an estimate for the method give `null`.
 */
export function trafficClimb(
  target: PublishedTrafficTarget,
  method: ClimbAverageMethod,
): number | null {
  if (target.stale || !THERMAL_TRAFFIC_TYPES.includes(target.trafficType)) return null;
  return target.climb?.[method] ?? null;
}

/** The levels of a warning that the pilot must see before all other traffic. */
const IMPORTANT_ALARM_LEVELS: TrafficAlarmLevel[] = ['important', 'urgent'];

export function hasImportantWarning({ alarmLevel }: PublishedTrafficTarget): boolean {
  return IMPORTANT_ALARM_LEVELS.includes(alarmLevel);
}

/**
 * Returns the `text-field` of the traffic labels.
 *
 * A higher zoom adds parts to the label. A target with an important or urgent
 * warning shows all parts at each zoom. `importantWarning` tells whether there
 * is such a target. Then no climb has a color, so that the warning stands out.
 */
export function trafficLabel(importantWarning: boolean): ExpressionSpecification {
  let name: ExpressionSpecification = ['get', 'name'];
  let altitude: ExpressionSpecification = ['get', 'altitude'];
  let climb: ExpressionSpecification = ['get', 'climb'];
  let climbColor: ExpressionSpecification = [
    'case',
    ['==', ['get', 'alarmLevel'], 'none'],
    CLIMB_COLOR,
    COLOR_SLATE_900,
  ];
  let climbStyle = {
    'text-font': ['literal', FONT_BOLD] as ExpressionSpecification,
    'text-color': importantWarning ? COLOR_SLATE_900 : climbColor,
  };
  let complete: ExpressionSpecification = ['format', name, {}, altitude, {}, climb, climbStyle];
  let ifImportant: ExpressionSpecification = [
    'in',
    ['get', 'alarmLevel'],
    ['literal', IMPORTANT_ALARM_LEVELS],
  ];

  return [
    'step',
    ['zoom'],
    ['case', ifImportant, complete, ['format', '', {}]],
    NAME_MIN_ZOOM,
    ['case', ifImportant, complete, ['format', name, {}]],
    ALTITUDE_MIN_ZOOM,
    ['case', ifImportant, complete, ['format', name, {}, altitude, {}]],
    CLIMB_MIN_ZOOM,
    complete,
  ];
}

function formatAltitude(
  { altitudeMslMeters, position }: PublishedTrafficTarget,
  { altitudeUnit, ownship, relativeAltitudeDistance }: TrafficLabelOptions,
): string {
  if (altitudeMslMeters === null) return '';

  let distance = ownship && calculateDistanceAndBearing(ownship.position, position).distanceMeters;
  let value =
    ownship && distance !== null && distance < relativeAltitudeDistance
      ? formatSigned(convertAltitude(altitudeMslMeters - ownship.altitudeMeters, altitudeUnit))
      : Math.round(convertAltitude(altitudeMslMeters, altitudeUnit));
  return `${value} ${altitudeUnit}`;
}

/** Formats a climb without its unit. Values in ft/min are multiples of 10. */
function formatClimb(climb: number | null, unit: VerticalSpeedUnit): string {
  if (climb === null) return '';
  let value = convertVerticalSpeed(climb, unit);
  return unit === 'ft/min' ? formatSigned(Math.round(value / 10) * 10) : formatSigned(value, 1);
}

export function trafficFeature(
  target: PublishedTrafficTarget,
  options: TrafficLabelOptions,
): GeoJSON.Feature<GeoJSON.Point, TrafficFeatureProperties> {
  let name =
    target.broadcastIdentity?.callsign ||
    target.broadcastIdentity?.registration ||
    target.flarmnet?.callSign ||
    target.flarmnet?.registration ||
    '';
  let altitude = formatAltitude(target, options);
  let climbMetersPerSecond = trafficClimb(target, options.climbAverageMethod);
  let climb = formatClimb(climbMetersPerSecond, options.verticalSpeedUnit);

  return {
    type: 'Feature',
    id: target.id,
    geometry: {
      type: 'Point',
      coordinates: [target.position.longitudeDegrees, target.position.latitudeDegrees],
    },
    properties: {
      id: target.id,
      trafficType: target.trafficType,
      alarmLevel: target.alarmLevel,
      stale: target.stale,
      trackDegrees: target.trackDegrees,
      name,
      // The gap belongs to the later part, so that a missing part leaves no gap.
      altitude: name && altitude ? PART_GAP + altitude : altitude,
      climb: (name || altitude) && climb ? PART_GAP + climb : climb,
      climbMetersPerSecond,
    },
  };
}

export function trafficFeatureCollection(
  targets: Iterable<PublishedTrafficTarget>,
  options: TrafficLabelOptions,
): GeoJSON.FeatureCollection<GeoJSON.Point, TrafficFeatureProperties> {
  return {
    type: 'FeatureCollection',
    features: Array.from(targets, (target) => trafficFeature(target, options)),
  };
}

export function trafficSourceDiff(
  delta: TrafficDelta,
  options: TrafficLabelOptions,
): GeoJSONSourceDiff {
  return {
    ...(delta.removed.length > 0 && { remove: delta.removed }),
    ...(delta.upserts.length > 0 && {
      add: delta.upserts.map((target) => trafficFeature(target, options)),
    }),
  };
}

export async function applyTrafficSourceUpdate(
  source: TrafficGeoJSONSource,
  update: TrafficUpdate,
  currentTargets: ReadonlyMap<string, PublishedTrafficTarget>,
  options: TrafficLabelOptions,
): Promise<void> {
  if (update.type === 'snapshot') {
    await source.setData(trafficFeatureCollection(currentTargets.values(), options));
    return;
  }

  let sourceError: unknown;
  let errorSubscription = source.on('error', (event) => {
    sourceError ??= event.error;
  });

  try {
    await source.updateData(trafficSourceDiff(update.value, options));
  } catch (error) {
    sourceError ??= error;
  } finally {
    errorSubscription.unsubscribe();
  }

  if (!sourceError) return;

  console.warn('Traffic source update failed. Rebuilding the source.', sourceError);
  await source.setData(trafficFeatureCollection(currentTargets.values(), options));
}
