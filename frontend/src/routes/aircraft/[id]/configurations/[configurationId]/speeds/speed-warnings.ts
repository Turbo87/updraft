import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
import type { Vne } from '#lib/protocol/generated/Vne.js';

import { m } from '#lib/paraglide/messages.js';

/** Ignores the rounding errors when two equal speeds have different units. */
const TOLERANCE_METERS_PER_SECOND = 0.001;

/** Returns how a speed contradicts the other speeds. */
export function speedWarning(
  speeds: AircraftSpeeds,
  kind: Exclude<keyof AircraftSpeeds, 'vne'>,
): string | undefined {
  let stallSpeed = speeds.stallSpeed?.speedMetersPerSecond ?? null;
  let speed = kind === 'stallSpeed' ? stallSpeed : speeds[kind];
  if (speed === null) return undefined;
  if (speeds.vne && isHigher(speed, speeds.vne.speedMetersPerSecond)) return m.speed_above_vne();
  if (kind === 'minApproach' && stallSpeed !== null && !isHigher(speed, stallSpeed)) {
    return m.approach_speed_too_low();
  }
  return undefined;
}

/** Returns a warning if a speed in the table is higher than the speed at a lower altitude. */
export function vneWarning({ speedMetersPerSecond, table }: Vne): string | undefined {
  let speeds = [speedMetersPerSecond, ...table.map((limit) => limit.speedMetersPerSecond)];
  let increases = speeds.some((speed, index) => index > 0 && isHigher(speed, speeds[index - 1]!));
  return increases ? m.vne_table_increases() : undefined;
}

/** Returns whether a speed in m/s is higher than another one, without rounding errors. */
export function isHigher(speed: number, other: number): boolean {
  return speed > other + TOLERANCE_METERS_PER_SECOND;
}
