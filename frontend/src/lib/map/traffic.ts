import type * as GeoJSON from 'geojson';
import type { ExpressionSpecification, GeoJSONSourceDiff } from 'maplibre-gl';
import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
import type { ClimbEstimates } from '#lib/protocol/generated/ClimbEstimates.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficDelta } from '#lib/protocol/generated/TrafficDelta.js';
import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';
import type { VerticalSpeedUnit } from '#lib/protocol/generated/VerticalSpeedUnit.js';

import { createExpression } from '@maplibre/maplibre-gl-style-spec';

import { formatAge } from '#lib/age.js';
import { BUDDY_COLORS, MUTED_BUDDY_COLORS } from '#lib/buddy-colors.js';
import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { formatSigned } from '#lib/quantity.js';
import { convertAltitude, convertVerticalSpeed } from '#lib/units.js';
import { FONT_BOLD } from './basemap-style';
import {
  COLOR_AMBER_500,
  COLOR_INDIGO_700,
  COLOR_ORANGE_500,
  COLOR_RED_600,
  COLOR_SKY_500,
  COLOR_SLATE_600,
  COLOR_SLATE_900,
  COLOR_WHITE,
} from './colors.generated';

export type TrafficFeatureProperties = {
  id: string;
  trafficType: TrafficType;
  alarmLevel: TrafficAlarmLevel;
  stale: boolean;
  old: boolean;
  trackDegrees: number | null;
  /** The color of the ring around a buddy. */
  buddyColor: BuddyColor | null;
  /** The parts of the label. Each part is empty without a value. */
  name: string;
  altitude: string;
  climb: string;
  /** The age of an old position, which replaces the altitude and the climb. */
  age: string;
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
export const NEUTRAL_CLIMB_METERS_PER_SECOND = 0.3;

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

export function climbsInThermals({ trafficType }: PublishedTrafficTarget): boolean {
  return THERMAL_TRAFFIC_TYPES.includes(trafficType);
}

/**
 * Returns the climb estimates of a traffic target, in m/s.
 *
 * Only traffic that can climb in thermals has estimates. A stale target gives `null`.
 */
export function thermalClimb(target: PublishedTrafficTarget): ClimbEstimates | null {
  if (target.stale || !climbsInThermals(target)) return null;
  return target.climb ?? null;
}

/**
 * Gives the average climb of a traffic target with the selected method, in m/s.
 *
 * A target without [climb estimates]{@link thermalClimb} gives `null`.
 */
export function trafficClimb(
  target: PublishedTrafficTarget,
  method: ClimbAverageMethod,
): number | null {
  return thermalClimb(target)?.[method] ?? null;
}

/** The levels of a warning that the pilot must see before all other traffic. */
const IMPORTANT_ALARM_LEVELS: TrafficAlarmLevel[] = ['important', 'urgent'];

export function hasImportantWarning({ alarmLevel }: PublishedTrafficTarget): boolean {
  return IMPORTANT_ALARM_LEVELS.includes(alarmLevel);
}

/**
 * Whether the map shows a target while it shows the whole flight of the target with the ID
 * `flightId`. The other targets would cover the flight at this small scale, but the map never hides
 * a warning.
 */
export function isShownWithFlight(target: PublishedTrafficTarget, flightId: string): boolean {
  return target.id === flightId || target.alarmLevel !== 'none';
}

const IF_IMPORTANT_WARNING: ExpressionSpecification = [
  'in',
  ['get', 'alarmLevel'],
  ['literal', IMPORTANT_ALARM_LEVELS],
];

/** The color of a traffic symbol, which shows only the warning level. */
export const ALARM_LEVEL_COLOR: ExpressionSpecification = [
  'match',
  ['get', 'alarmLevel'],
  'low',
  COLOR_AMBER_500,
  'important',
  COLOR_ORANGE_500,
  'urgent',
  COLOR_RED_600,
  COLOR_WHITE,
];

/**
 * Returns the `text-field` of the traffic labels.
 *
 * A higher zoom adds parts to the label. A target with an important or urgent
 * warning shows all parts at each zoom, in bold and in the color of its symbol.
 * `importantWarning` tells whether there is such a target. Then no climb has its
 * own color, so that the warning stands out.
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
  let bold: ExpressionSpecification = ['literal', FONT_BOLD];
  let climbStyle = {
    'text-font': bold,
    'text-color': importantWarning ? COLOR_SLATE_900 : climbColor,
  };
  let complete: ExpressionSpecification = ['format', name, {}, altitude, {}, climb, climbStyle];
  let warningStyle = { 'text-font': bold, 'text-color': ALARM_LEVEL_COLOR };
  let warning: ExpressionSpecification = [
    'format',
    name,
    warningStyle,
    altitude,
    warningStyle,
    climb,
    warningStyle,
  ];

  return [
    'step',
    ['zoom'],
    ['case', IF_IMPORTANT_WARNING, warning, ['format', '', {}]],
    NAME_MIN_ZOOM,
    ['case', IF_IMPORTANT_WARNING, warning, ['format', name, {}]],
    ALTITUDE_MIN_ZOOM,
    ['case', IF_IMPORTANT_WARNING, warning, ['format', name, {}, altitude, {}]],
    CLIMB_MIN_ZOOM,
    ['case', IF_IMPORTANT_WARNING, warning, complete],
  ];
}

/** The opacity of the symbol, the label, and the ring of a target. */
export const TRAFFIC_OPACITY: ExpressionSpecification = [
  'case',
  ['boolean', ['get', 'stale'], false],
  0.45,
  1,
];

/** The opacity of a muted ring in relation to `TRAFFIC_OPACITY`. */
const MUTED_RING_OPACITY = 0.45;

function buddyColorExpression(colors: Record<BuddyColor, string>): ExpressionSpecification {
  return ['to-color', ['get', ['get', 'buddyColor'], ['literal', colors]]];
}

/**
 * Returns the color and the opacity of the rings around buddies.
 *
 * With `importantWarning`, only the targets with an important or urgent warning keep their ring
 * color. The other rings are muted, so that the warning stands out.
 */
export function buddyRing(importantWarning: boolean): {
  color: ExpressionSpecification;
  opacity: ExpressionSpecification;
} {
  let color = buddyColorExpression(BUDDY_COLORS);
  if (!importantWarning) return { color, opacity: TRAFFIC_OPACITY };
  return {
    color: ['case', IF_IMPORTANT_WARNING, color, buddyColorExpression(MUTED_BUDDY_COLORS)],
    opacity: ['*', TRAFFIC_OPACITY, ['case', IF_IMPORTANT_WARNING, 1, MUTED_RING_OPACITY]],
  };
}

/** The `text-field` of the labels of old positions. */
export const OLD_TRAFFIC_LABEL: ExpressionSpecification = [
  'step',
  ['zoom'],
  ['format', '', {}],
  NAME_MIN_ZOOM,
  ['format', ['get', 'name'], {}, ['get', 'age'], {}],
];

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
  records: TrafficRecords = {},
): GeoJSON.Feature<GeoJSON.Point, TrafficFeatureProperties> {
  let name = target.identity.competitionId ?? target.identity.registration ?? '';
  let altitude = target.old ? '' : formatAltitude(target, options);
  let age = target.old ? formatAge(target.positionAgeSeconds) : '';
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
      old: target.old,
      trackDegrees: target.trackDegrees,
      buddyColor: records[target.id]?.buddyColor ?? null,
      name,
      // The gap belongs to the later part, so that a missing part leaves no gap.
      altitude: name && altitude ? PART_GAP + altitude : altitude,
      climb: (name || altitude) && climb ? PART_GAP + climb : climb,
      age: name && age ? PART_GAP + age : age,
      climbMetersPerSecond,
    },
  };
}

export function trafficFeatureCollection(
  targets: Iterable<PublishedTrafficTarget>,
  options: TrafficLabelOptions,
  records: TrafficRecords = {},
): GeoJSON.FeatureCollection<GeoJSON.Point, TrafficFeatureProperties> {
  return {
    type: 'FeatureCollection',
    features: Array.from(targets, (target) => trafficFeature(target, options, records)),
  };
}

export function trafficSourceDiff(
  delta: TrafficDelta,
  options: TrafficLabelOptions,
  records: TrafficRecords = {},
): GeoJSONSourceDiff {
  return {
    ...(delta.removed.length > 0 && { remove: delta.removed }),
    ...(delta.upserts.length > 0 && {
      add: delta.upserts.map((target) => trafficFeature(target, options, records)),
    }),
  };
}
