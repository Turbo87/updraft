import type { PolarPoint } from '#lib/protocol/generated/PolarPoint.js';
import type { PolarPreview } from '#lib/protocol/generated/PolarPreview.js';
import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
import type { PublishedPolar } from '#lib/protocol/generated/PublishedPolar.js';

type Point = [kilometersPerHour: number, sink: number];

/** Returns polar values from speeds in km/h and sink rates in m/s. */
export function polarValuesFixture(
  points: [Point, Point, Point],
  referenceMassKilograms: number,
): PolarValues {
  let point = ([speed, sink]: Point): PolarPoint => ({
    speedMetersPerSecond: speed / 3.6,
    sinkMetersPerSecond: sink,
  });
  let [first, second, third] = points;
  return { points: [point(first), point(second), point(third)], referenceMassKilograms };
}

/** Stands in for the calculation in the core. */
export function previewPolarFixture(values: PolarValues): PolarPreview {
  let [p, q, r] = values.points;
  let slope = (from: PolarPoint, to: PolarPoint) =>
    (to.sinkMetersPerSecond - from.sinkMetersPerSecond) /
    (to.speedMetersPerSecond - from.speedMetersPerSecond);
  let a = (slope(q, r) - slope(p, q)) / (r.speedMetersPerSecond - p.speedMetersPerSecond);
  let b = slope(p, q) - a * (p.speedMetersPerSecond + q.speedMetersPerSecond);
  let c = p.sinkMetersPerSecond - (a * p.speedMetersPerSecond + b) * p.speedMetersPerSecond;
  let coefficients: [number, number, number] = [a, b, c];
  if (!coefficients.every(Number.isFinite)) return { coefficients: null, evaluation: null };
  let sink = (speed: number) => (a * speed + b) * speed + c;
  let minSinkSpeed = -b / (2 * a);
  let bestGlideSpeed = Math.sqrt(c / a);
  let fastest = Math.max(...values.points.map((point) => point.speedMetersPerSecond));
  let usable =
    a > 0 &&
    b < 0 &&
    sink(minSinkSpeed) > 0 &&
    minSinkSpeed < fastest &&
    values.referenceMassKilograms > 0;
  if (!usable) return { coefficients, evaluation: null };
  return {
    coefficients,
    evaluation: {
      coefficients,
      bestGlideRatio: bestGlideSpeed / sink(bestGlideSpeed),
      bestGlideSpeedMetersPerSecond: bestGlideSpeed,
      minSinkMetersPerSecond: sink(minSinkSpeed),
      minSinkSpeedMetersPerSecond: minSinkSpeed,
    },
  };
}

export function publishedPolarFixture(values: PolarValues): PublishedPolar {
  return { values, evaluation: previewPolarFixture(values).evaluation! };
}

/** The polar of the LS 8 with 15 m. */
export const LS8_15M_POLAR = publishedPolarFixture(
  polarValuesFixture(
    [
      [90, 0.6],
      [130, 0.97],
      [170, 1.92],
    ],
    346.5,
  ),
);

/** The polar of the LS 8 with 18 m. */
export const LS8_18M_POLAR = publishedPolarFixture(
  polarValuesFixture(
    [
      [90, 0.53],
      [130, 0.92],
      [170, 1.88],
    ],
    376.2,
  ),
);

/** A polar like the one of an ASK 21. */
export const ASK21_POLAR = publishedPolarFixture(
  polarValuesFixture(
    [
      [80, 0.72],
      [120, 1.14],
      [160, 2.3],
    ],
    570,
  ),
);
