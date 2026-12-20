import type { Geometry, Position } from 'geojson';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

/** The size of the square view box, in view box units. */
const VIEW_BOX_SIZE = 100;
/** The space between the outline and the view box edge, in view box units. */
const PADDING = 8;

/** An airspace shape and the selected position in a square view box of size 100. */
export type AirspaceOutline = {
  /** The SVG path data of the outer rings. */
  path: string;
  /** The selected position, as x and y. */
  point: [number, number];
};

/** Gets the outer rings of a polygon geometry, or `null` for other geometry types. */
export function outerRings(geometry: Geometry): Position[][] | null {
  if (geometry.type === 'Polygon') return [geometry.coordinates[0]];
  if (geometry.type === 'MultiPolygon') return geometry.coordinates.map((polygon) => polygon[0]);
  return null;
}

/**
 * Projects the outer rings of an airspace polygon and the selected position
 * into a square view box, with north up.
 *
 * The projection scales the longitudes with the cosine of the latitude of the
 * selected position, so the shape keeps its proportions. The outline fills the
 * view box in its longer direction and is centered in the other direction.
 * Holes are not drawn. Other geometry types give `null`.
 */
export function airspaceOutline(geometry: Geometry, position: LatLon): AirspaceOutline | null {
  let rings = outerRings(geometry);
  if (!rings) return null;

  let scale = Math.cos((position.latitudeDegrees * Math.PI) / 180);
  let points = rings.flat();
  let xs = points.map(([longitude]) => longitude * scale);
  let ys = points.map(([, latitude]) => latitude);
  let [minX, maxX, minY, maxY] = [
    Math.min(...xs),
    Math.max(...xs),
    Math.min(...ys),
    Math.max(...ys),
  ];
  let size = Math.max(maxX - minX, maxY - minY);
  let offsetX = (size - (maxX - minX)) / 2;
  let offsetY = (size - (maxY - minY)) / 2;
  let extent = VIEW_BOX_SIZE - 2 * PADDING;

  function project(longitude: number, latitude: number): [number, number] {
    return [
      PADDING + ((longitude * scale - minX + offsetX) / size) * extent,
      PADDING + ((maxY - latitude + offsetY) / size) * extent,
    ];
  }

  let path = rings
    .map((ring) => {
      let segments = ring.map(([longitude, latitude]) =>
        project(longitude, latitude)
          .map((value) => value.toFixed(1))
          .join(' '),
      );
      return `M${segments.join('L')}Z`;
    })
    .join('');
  // The ring longitudes can be outside ±180° near the antimeridian.
  let centerLongitude = (minX + maxX) / 2 / scale;
  let longitude = position.longitudeDegrees;
  longitude += Math.round((centerLongitude - longitude) / 360) * 360;
  let point = project(longitude, position.latitudeDegrees);
  return { path, point: [round(point[0]), round(point[1])] };
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
