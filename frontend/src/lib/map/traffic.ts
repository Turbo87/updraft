import type * as GeoJSON from 'geojson';
import type { ErrorEvent, GeoJSONSource, GeoJSONSourceDiff, Subscription } from 'maplibre-gl';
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

import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { formatSigned } from '#lib/quantity.js';
import { convertAltitude, convertVerticalSpeed } from '#lib/units.js';

type TrafficGeoJSONSource = Pick<GeoJSONSource, 'setData' | 'updateData'> & {
  on(type: 'error', listener: (event: ErrorEvent) => void): Subscription;
};

export type TrafficFeatureProperties = {
  id: string;
  trafficType: TrafficType;
  alarmLevel: TrafficAlarmLevel;
  stale: boolean;
  trackDegrees: number | null;
  label: string | null;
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

function altitudeLabel(
  { altitudeMslMeters, position }: PublishedTrafficTarget,
  { altitudeUnit, ownship, relativeAltitudeDistance }: TrafficLabelOptions,
): string | null {
  if (altitudeMslMeters === null) return null;

  let distance = ownship && calculateDistanceAndBearing(ownship.position, position).distanceMeters;
  let value =
    ownship && distance !== null && distance < relativeAltitudeDistance
      ? formatSigned(convertAltitude(altitudeMslMeters - ownship.altitudeMeters, altitudeUnit))
      : Math.round(convertAltitude(altitudeMslMeters, altitudeUnit));
  return `${value} ${altitudeUnit}`;
}

export function trafficFeature(
  target: PublishedTrafficTarget,
  options: TrafficLabelOptions,
): GeoJSON.Feature<GeoJSON.Point, TrafficFeatureProperties> {
  let { verticalSpeedUnit, climbAverageMethod } = options;
  let name =
    target.broadcastIdentity?.callsign ||
    target.broadcastIdentity?.registration ||
    target.flarmnet?.callSign ||
    target.flarmnet?.registration;
  let climb = trafficClimb(target, climbAverageMethod);
  let climbValue =
    climb === null
      ? null
      : convertVerticalSpeed(climb, verticalSpeedUnit).toFixed(
          verticalSpeedUnit === 'ft/min' ? 0 : 1,
        );
  let climbLabel =
    climbValue !== null && Number(climbValue) > 0 ? `+${climbValue} ${verticalSpeedUnit}` : null;
  let label = [name, altitudeLabel(target, options), climbLabel].filter(Boolean).join('\n') || null;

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
      label,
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
