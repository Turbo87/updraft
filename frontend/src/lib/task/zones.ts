import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';
import type { Leg } from './legs.js';

import { m } from '#lib/paraglide/messages.js';
import { formatDisplayNumber } from '#lib/quantity.js';

/** Returns the role of the point with this index in a task with `count` points. */
export function zoneRole(index: number, count: number): keyof RuleSetZones {
  if (index === 0) return 'start';
  return index === count - 1 ? 'finish' : 'turnpoint';
}

/**
 * Returns the own zone of a point, or the zone that the rule set gives to its role. The point has this
 * index in a task with `count` points.
 */
export function zoneOf(point: TaskPoint, index: number, count: number, zones: RuleSetZones): Zone {
  return point.zone ?? zones[zoneRole(index, count)];
}

/**
 * Returns the points `after` a change of the points `before`. A point with another role than before
 * loses its own zone, so that it gets the zone of the rule set for its new role.
 */
export function withRoleZones(before: TaskPoint[], after: TaskPoint[]): TaskPoint[] {
  let roles = new Map(before.map(({ id }, index) => [id, zoneRole(index, before.length)]));
  return after.map((point, index) =>
    point.zone && roles.get(point.id) !== zoneRole(index, after.length)
      ? { ...point, zone: undefined }
      : point,
  );
}

/**
 * Tells whether two points have the same zone of their own, or both have none. The tolerance covers the
 * rounding error that a value can get on its way through the core.
 */
export function zonesMatch(a: Zone | undefined, b: Zone | undefined): boolean {
  if (!a || !b) return a === b;
  let isNear = (a: number | null, b: number | null) =>
    a === null || b === null ? a === b : Math.abs(a - b) < 0.001;
  return (
    a.style === b.style &&
    a.line === b.line &&
    a.distanceToEdge === b.distanceToEdge &&
    isNear(a.r1Meters, b.r1Meters) &&
    isNear(a.a1Degrees, b.a1Degrees) &&
    isNear(a.r2Meters, b.r2Meters) &&
    isNear(a.a2Degrees, b.a2Degrees) &&
    isNear(a.a12Degrees, b.a12Degrees)
  );
}

/** Tells whether a zone that is not a line is one full circle. */
export function isCylinder({ a1Degrees, r2Meters, a2Degrees }: Zone): boolean {
  return a1Degrees === 180 && (r2Meters === 0 || a2Degrees === 180);
}

/**
 * Returns the length in meters by which the finish makes the distances of a task shorter than those to its
 * center: the radius of a cylinder with `distanceToEdge`, or 0. The task has at least one point.
 */
export function finishReduction(points: TaskPoint[], zones: RuleSetZones): number {
  let last = points.length - 1;
  let zone = zoneOf(points[last], last, points.length, zones);
  let endsAtEdge = zone.distanceToEdge && !zone.line && isCylinder(zone);
  return endsAtEdge ? (zone.r1Meters ?? 0) : 0;
}

/**
 * Tells whether a zone that is not a line contains the place at the end of a leg from the task point. `axis` is the
 * direction in which the zone opens, see `zoneAxis()`. Without a direction, only the full circles of the zone count, as
 * on the map.
 */
export function isInZone(
  { r1Meters, a1Degrees, r2Meters, a2Degrees }: Zone,
  axis: number | null,
  { distanceMeters, bearingDegrees }: Leg,
): boolean {
  if (axis === null) {
    if (a1Degrees < 180) return a2Degrees === 180 && distanceMeters <= r2Meters;
    // The inner sector alone has no direction. The map then shows no hole around it.
    if (a2Degrees > 0) return distanceMeters <= (r1Meters ?? Infinity);
    axis = 0;
  }
  let angle = Math.abs(((bearingDegrees - axis + 900) % 360) - 180);
  // With an angle of 0°, no place inside of R2 belongs to the zone, not even its center.
  let hasInnerSector = a2Degrees > 0;
  if (hasInnerSector && distanceMeters <= r2Meters && angle <= a2Degrees) return true;
  let isInRing = distanceMeters >= r2Meters && distanceMeters <= (r1Meters ?? Infinity);
  return isInRing && angle <= a1Degrees;
}

/** Tells whether a zone that is not a line is a sector of 90° with a cylinder around the point. */
export function isKeyhole({ a1Degrees, r2Meters, a2Degrees }: Zone): boolean {
  return a1Degrees === 45 && r2Meters > 0 && a2Degrees === 180;
}

/**
 * Returns the type and the size of a line or a cylinder, such as `Line 20 km`, and the name of all
 * other zones. A `10 km Keyhole` is only the exact zone of the German contest rules, and an
 * `Open Keyhole` only that of the DMSt and FAI rules. A `Custom Keyhole` also has a sector of 90° and a
 * full cylinder, but other values.
 */
export function zoneText(zone: Zone): string {
  let { style, r1Meters, r2Meters, line } = zone;
  if (r1Meters !== null && line) return m.task_line({ length: zoneLength(2 * r1Meters) });
  if (r1Meters !== null && isCylinder(zone)) {
    return m.task_cylinder({ radius: zoneLength(r1Meters) });
  }
  if (!isKeyhole(zone)) return m.task_custom_zone();
  if (style === 'symmetrical' && r2Meters === 500) {
    if (r1Meters === 10_000) return m.task_keyhole();
    if (r1Meters === null) return m.task_open_keyhole();
  }
  return m.task_custom_keyhole();
}

/** Returns a length in m or km, because the contest rules do not use the units of the settings. */
export function zoneLength(meters: number): string {
  if (meters < 1000) return `${formatDisplayNumber(meters, { min: 0, max: 0 })}\u00a0m`;
  return `${formatDisplayNumber(meters / 1000, { min: 0, max: 2 })}\u00a0km`;
}
