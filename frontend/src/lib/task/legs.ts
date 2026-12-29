import type { Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { Geodesic } from 'geographiclib-geodesic';

import { routeCoordinates } from '#lib/map/task-route.js';
import { formatBearing, formatDistance } from '#lib/units.js';
import { finishReduction } from './zones.js';

/** The line between two places, such as two task points that follow each other. */
export type Leg = {
  distanceMeters: number;
  /** The true direction at the start of the leg, in degrees from 0 to 360. */
  bearingDegrees: number;
};

/**
 * Calculates the leg between two places on the WGS84 ellipsoid, as the core does. A place has its
 * longitude and its latitude in degrees.
 *
 * `calculateDistanceAndBearing()` uses a sphere. For a task of 1000 km, its error can be some
 * kilometers.
 */
export function legBetween(from: Position, to: Position): Leg {
  let { s12 = 0, azi1 = 0 } = Geodesic.WGS84.Inverse(from[1], from[0], to[1], to[0]);
  return { distanceMeters: s12, bearingDegrees: (azi1 + 360) % 360 };
}

/**
 * Calculates the legs between the centers of the task points. A leg has the index of its first point. The
 * last leg can end at the edge of the finish, see `finishReduction()`. `zones` has the zones of the rule set.
 */
export function taskLegs(points: TaskPoint[], zones: RuleSetZones): Leg[] {
  let route = routeCoordinates(points);
  let legs = route.slice(1).map((position, index) => legBetween(route[index], position));
  let last = legs.at(-1);
  if (last) last.distanceMeters = shorten(last.distanceMeters, finishReduction(points, zones));
  return legs;
}

/** Returns a distance to the center of the finish without its last part, but not less than 0. */
export function shorten(meters: number, finishReduction: number): number {
  return Math.max(0, meters - finishReduction);
}

export function totalDistance(legs: Leg[]): number {
  return legs.reduce((sum, { distanceMeters }) => sum + distanceMeters, 0);
}

/** Formats the length of a leg and its share of the total distance in meters, such as `185 km · 39 %`. */
export function formatLegLength(leg: Leg, total: number, unit: DistanceUnit): string {
  // All points of a task can be at the same place.
  let share = total > 0 ? Math.round((leg.distanceMeters / total) * 100) : 0;
  return `${formatDistance(leg.distanceMeters, unit)}\u00a0${unit} · ${share}\u00a0%`;
}

/** Formats a leg as `formatLegLength()` does and adds its direction, such as `185 km · 39 % · 087°`. */
export function formatLeg(leg: Leg, total: number, unit: DistanceUnit): string {
  return `${formatLegLength(leg, total, unit)} · ${formatBearing(leg.bearingDegrees)}`;
}
