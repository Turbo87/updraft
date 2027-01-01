import type { Feature, Point } from 'geojson';

export const WAYPOINT_KIND = {
  UNKNOWN: 0,
  WAYPOINT: 1,
  AIRFIELD_GRASS: 2,
  OUTLANDING: 3,
  GLIDING_AIRFIELD: 4,
  AIRFIELD_SOLID: 5,
  MOUNTAIN_PASS: 6,
  MOUNTAIN_TOP: 7,
  PG_TAKEOFF: 20,
  PG_LANDING_ZONE: 21,
} as const;

export const LANDABLE_WAYPOINT_KINDS: number[] = [
  WAYPOINT_KIND.AIRFIELD_GRASS,
  WAYPOINT_KIND.OUTLANDING,
  WAYPOINT_KIND.GLIDING_AIRFIELD,
  WAYPOINT_KIND.AIRFIELD_SOLID,
];

/** The smallest map zoom that shows waypoints. Farther out, they would cover most of the map. */
export const MIN_WAYPOINT_ZOOM = 6;

export type WaypointProperties = {
  id: string;
  sourceName: string;
  name: string;
  kind: number;
  /** The elevation from the file in meters above MSL. Absent when the file has no valid elevation. */
  elevationMeters?: number;
  /**
   * The terrain elevation in meters above MSL, only when it replaces a missing or unknown elevation
   * from the file.
   */
  terrainElevationMeters?: number;
  runwayDirection?: number;
  runwayLengthMeters?: number;
  runwayWidthMeters?: number;
  frequency: string;
  notes: string;
  /** The number of images. Absent without images. */
  imageCount?: number;
};

export type WaypointFeature = Feature<Point, WaypointProperties>;
