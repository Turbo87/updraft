import type { Geometry, Polygon, Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';
import type { ZoneStyle } from '#lib/protocol/generated/ZoneStyle.js';

import { describe, expect, it } from 'vitest';

import { legBetween } from '#lib/task/legs.js';
import { DAEC_KEYHOLE, RACING_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
import { zoneAxis, zoneFeatures } from './task-zones';

const NO_MARKS = { selectedId: null, nextId: null };

function task(...places: Position[]): TaskPoint[] {
  return places.map(([longitudeDegrees, latitudeDegrees], id) => {
    let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 0 };
    return { id, target: { type: 'waypoint', ...target } };
  });
}

/** Rounds a direction to 0.001°, so that rounding errors do not matter. */
function roundDegrees(degrees: number): number {
  return (Math.round(degrees * 1000) % 360_000) / 1000;
}

describe('zoneAxis()', () => {
  function axes(...places: Position[]) {
    let points = task(...places);
    return points.map((_, index) => {
      let axis = zoneAxis(points, index, DAEC_KEYHOLE);
      return axis === null ? null : roundDegrees(axis);
    });
  }

  it('points away from both legs', () => {
    expect(axes([7, 50], [8, 50], [8, 51])).toEqual([269.617, 135.192, 0]);
    expect(axes([7, 50], [8, 50], [8, 49])).toEqual([269.617, 45.192, 180]);
    expect(axes([7, 50], [7, 51], [7, 50])).toEqual([180, 0, 180]);
    expect(axes([179, 0], [-180, 0], [-180, 1])).toEqual([270, 135, 0]);
  });

  it('measures the direction of each leg at the point', () => {
    // Exact values for WGS84. SeeYou measures the leg to a point at its start, which gives 36.394°
    // for the first turnpoint.
    expect(axes([7, 50], [12, 53], [8, 48], [7, 50])).toEqual([224.193, 38.352, 183.835, 341.411]);
  });

  it('points to the left of the course when the legs are in a straight line', () => {
    expect(axes([7, 49], [7, 50], [7, 51])).toEqual([180, 270, 0]);
    expect(axes([7, 51], [7, 50], [7, 49])).toEqual([0, 90, 180]);
    expect(axes([6, 0], [7, 0], [8, 0])).toEqual([270, 0, 90]);
  });

  it('skips neighbors at the same place', () => {
    let [a, b] = [
      [7, 50],
      [8, 50],
    ];
    expect(axes(a, a, b)).toEqual([269.617, 269.617, 90.383]);
    expect(axes(a, b, b, a)).toEqual([269.617, 90.383, 90.383, 269.617]);
  });

  it('has no direction without another place', () => {
    expect(axes([7, 50])).toEqual([null]);
    expect(axes([7, 50], [7, 50], [7, 50])).toEqual([null, null, null]);
  });

  /** Returns the directions of a zone with this style at each point of a route. */
  function styled(style: ZoneStyle, ...places: Position[]) {
    let points = task(...places);
    let zone = zoneFixture({ style, a12Degrees: 30 });
    return points.map((_, index) => roundDegrees(zoneAxis(points, index, zone) ?? NaN));
  }

  it('points away from the point of the style', () => {
    let route = [
      [0, 0],
      [1, 0],
      [1, 1],
      [1, 2],
    ];
    expect(styled('fixed', ...route)).toEqual([210, 210, 210, 210]);
    expect(styled('toNextPoint', ...route)).toEqual([270, 180, 180, 0]);
    expect(styled('toPreviousPoint', ...route)).toEqual([270, 90, 0, 0]);
    // The start has no direction to itself, so its only leg counts. The ellipsoid gives 45.197°.
    expect(styled('toStartPoint', ...route.slice(0, 3))).toEqual([270, 90, 45.197]);
  });

  it('points away from the legs when the style has no point at another place', () => {
    let route = [
      [0, 0],
      [1, 0],
      [1, 1],
      [0, 0],
    ];
    let symmetrical = styled('symmetrical', ...route);
    let toStart = styled('toStartPoint', ...route);
    expect([toStart[0], toStart[3]]).toEqual([symmetrical[0], symmetrical[3]]);
  });
});

describe('zoneFeatures()', () => {
  function geometries(...places: Position[]) {
    let { features } = zoneFeatures(task(...places), RACING_ZONES, NO_MARKS);
    return features.map(({ geometry }) => geometry);
  }

  /** Returns the distance and the direction of a position from a center. */
  function polar(center: Position, position: Position): [meters: number, degrees: number] {
    let { distanceMeters, bearingDegrees } = legBetween(center, position);
    return [distanceMeters, bearingDegrees];
  }
  let near = (meters: number, degrees: number) => [
    expect.closeTo(meters, 3),
    expect.closeTo(degrees, 3),
  ];

  it('draws the start line at a right angle to the first leg', () => {
    let start = [7, 50];
    let [line] = geometries(start, [8, 50]);
    if (line.type !== 'LineString') throw new Error('The start is not a line');
    let [left, middle, right] = line.coordinates;
    expect(polar(start, left)).toEqual(near(10_000, 179.617));
    expect(middle).toEqual(start);
    expect(polar(start, right)).toEqual(near(10_000, 359.617));
  });

  /** Returns the directions of the corners that an outline has at a distance from its center. */
  function cornersAt(meters: number, center: Position, geometry: Geometry) {
    if (geometry.type !== 'Polygon') throw new Error('The zone is not a polygon');
    let [ring, ...holes] = geometry.coordinates;
    expect(holes).toEqual([]);
    expect(ring.at(-1)).toEqual(ring[0]);
    let corners = ring.slice(0, -1).map((position) => polar(center, position));
    return corners
      .filter(([distance]) => Math.abs(distance - meters) < 0.001)
      .map(([, degrees]) => roundDegrees(degrees));
  }
  /** Returns the directions of an arc with a corner for each 3°, clockwise from the first one. */
  function arc(from: number, degrees: number) {
    return Array.from({ length: degrees / 3 + 1 }, (_, step) => (from + step * 3) % 360);
  }

  it('draws a keyhole as one ring', () => {
    let turnpoint = [180, 0];
    let [, keyhole] = geometries([179, 0], turnpoint, [-180, 1]);
    expect(cornersAt(10_000, turnpoint, keyhole)).toEqual(arc(90, 90));
    expect(cornersAt(500, turnpoint, keyhole)).toEqual(arc(180, 270));
    // The ring does not go around the world.
    let longitudes = (keyhole as Polygon).coordinates[0].map(([longitude]) => longitude);
    for (let longitude of longitudes) expect(Math.abs(longitude - 180)).toBeLessThan(0.1);
  });

  it('draws the finish as a cylinder', () => {
    let finish = [8, 50];
    let [, cylinder] = geometries([7, 50], finish);
    expect(cornersAt(5_000, finish, cylinder)).toEqual(arc(0, 360));
  });

  /** Returns the rings of a zone at a turnpoint. They have longitudes and latitudes. */
  function rings(center: Position, values: Partial<Zone>) {
    let points = task([7, 50], center, [7, 51]);
    points[1].zone = zoneFixture(values);
    let { features } = zoneFeatures(points, RACING_ZONES, NO_MARKS);
    let { geometry } = features[1];
    if (geometry.type !== 'Polygon') throw new Error('The zone is not a polygon');
    return geometry.coordinates;
  }
  /** Returns the distance and the direction of each corner of a ring. The center has the direction 0. */
  function corners(center: Position, ring: Position[]) {
    expect(ring.at(-1)).toEqual(ring[0]);
    return ring.slice(0, -1).map((position) => {
      let [meters, degrees] = polar(center, position);
      return [Math.round(meters), meters < 0.001 ? 0 : Math.round(degrees) % 360];
    });
  }
  let at = (meters: number, degrees: number[]) => degrees.map((it) => [meters, it]);

  it('draws each combination of the two sectors', () => {
    let center = [8, 50];
    // The zone opens to the east.
    let fixed = { style: 'fixed', a12Degrees: 270, r1Meters: 9_000, a1Degrees: 6 } as const;
    let outer = at(9_000, [84, 87, 90, 93, 96]);
    let shape = (values: Partial<Zone>) => {
      let outlines = rings(center, { ...fixed, ...values });
      return outlines.map((ring) => corners(center, ring));
    };

    expect(shape({})).toEqual([[...outer, [0, 0]]]);
    expect(shape({ r2Meters: 4_000 })).toEqual([[...outer, ...at(4_000, [96, 93, 90, 87, 84])]]);
    let narrow = { r2Meters: 4_000, a2Degrees: 3 };
    expect(shape(narrow)).toEqual([
      [...outer, ...at(4_000, [96, 93]), [0, 0], ...at(4_000, [87, 84])],
    ]);
    let wide = { r2Meters: 4_000, a2Degrees: 9 };
    expect(shape(wide)).toEqual([
      [...outer, ...at(4_000, [96, 99]), [0, 0], ...at(4_000, [81, 84])],
    ]);

    let circle = new Set(arc(0, 357));
    let ring = { a1Degrees: 180, r2Meters: 4_000 };
    let directions = shape(ring).map((it) => new Set(it.map(([, degrees]) => degrees)));
    expect(directions).toEqual([circle, circle]);
    expect(shape({ ...ring, a2Degrees: 180 })).toHaveLength(1);
  });

  describe('for a sector without an outer limit', () => {
    let center = [8, 50];
    /** Returns the features of a sector that opens to the east with 6° to each side. */
    function openSector(values: Partial<Zone>) {
      let points = task([7, 50], center, [7, 51]);
      let sector = { r1Meters: null, a1Degrees: 6, style: 'fixed', a12Degrees: 270 } as const;
      points[1].zone = zoneFixture({ ...sector, ...values });
      let { features } = zoneFeatures(points, RACING_ZONES, NO_MARKS);
      return features.slice(1, -1);
    }
    let keyhole = { r2Meters: 500, a2Degrees: 180 };

    it('draws bands that fade out over 10 km', () => {
      let bands = openSector(keyhole).filter(({ geometry }) => geometry.type === 'Polygon');
      expect(bands).toHaveLength(24);
      for (let [index, { geometry, properties }] of bands.entries()) {
        expect(properties).toEqual({
          selected: false,
          next: false,
          outlined: false,
          opacity: expect.closeTo(1 - index / 24),
        });
        let [ring] = (geometry as Polygon).coordinates;
        let radii = new Set(corners(center, ring).map(([meters]) => meters));
        let near = 500 + (index * 10_000) / 24;
        expect(radii).toEqual(new Set([near, near + 10_000 / 24].map(Math.round)));
      }
      let [{ geometry }] = bands;
      let directions = corners(center, (geometry as Polygon).coordinates[0]);
      expect(directions).toEqual([...at(917, [84, 87, 90, 93, 96]), ...at(500, arc(96, 348))]);
    });

    it('draws the inner edge and sides that fade out, but no outer edge', () => {
      let lines = openSector(keyhole).flatMap(({ geometry, properties }) => {
        if (geometry.type === 'Polygon') return [];
        let parts = geometry.type === 'LineString' ? [geometry.coordinates] : geometry.coordinates;
        return parts.map((line) => ({
          opacity: properties.opacity,
          ends: [line[0], line.at(-1)!].map((position) => polar(center, position).map(Math.round)),
        }));
      });
      expect(lines).toHaveLength(1 + 2 * 24);
      expect(lines[0]).toEqual({ opacity: 1, ends: at(500, [96, 84]) });
      expect(lines.slice(1, 3)).toEqual([
        { opacity: 1, ends: at(500, [84]).concat(at(917, [84])) },
        { opacity: 1, ends: at(500, [96]).concat(at(917, [96])) },
      ]);
      expect(lines.at(-1)).toEqual({
        opacity: expect.closeTo(1 / 24),
        ends: at(10_083, [96]).concat(at(10_500, [96])),
      });
    });

    it('draws only the sides without an inner radius', () => {
      let lines = openSector({}).filter(({ geometry }) => geometry.type !== 'Polygon');
      expect(lines).toHaveLength(24);
    });

    it('has a normal outline without a direction', () => {
      let points = task([7, 50]);
      points[0].zone = zoneFixture({ ...keyhole, r1Meters: null, a1Degrees: 45 });
      let marks = { selectedId: 0, nextId: null };
      let [{ geometry, properties }, ...others] = zoneFeatures(
        points,
        RACING_ZONES,
        marks,
      ).features;
      expect(others).toEqual([]);
      expect(properties).toEqual({ selected: true, next: false, outlined: true, opacity: 1 });
      expect(cornersAt(500, [7, 50], geometry)).toEqual(arc(0, 360));
    });
  });

  it('marks the zone of the next point', () => {
    let points = task([7, 50], [8, 50], [8, 51]);
    points[1].zone = zoneFixture({ r1Meters: null, a1Degrees: 45, r2Meters: 500, a2Degrees: 180 });
    let { features } = zoneFeatures(points, RACING_ZONES, { selectedId: null, nextId: 1 });
    // The sector without an outer limit has many parts.
    expect(features.map(({ properties }) => properties.next)).toEqual([
      false,
      ...Array.from({ length: features.length - 2 }, () => true),
      false,
    ]);
  });

  it('draws no line and no sector without a direction', () => {
    expect(geometries([7, 50])).toEqual([]);

    let place = [7, 50];
    let [turnpoint, finish] = geometries(place, place, place);
    expect(cornersAt(500, place, turnpoint)).toEqual(arc(0, 360));
    expect(cornersAt(5_000, place, finish)).toEqual(arc(0, 360));

    let start = zoneFixture({ r1Meters: 5_000, r2Meters: 2_000 });
    let { features } = zoneFeatures(task(place), { ...RACING_ZONES, start }, NO_MARKS);
    expect(features[0].geometry.coordinates).toHaveLength(2);
  });
});
