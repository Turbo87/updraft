/** A place on the screen in CSS pixels. */
type Place = { x: number; y: number };

/** Returns the distance from a place on the screen to the nearest one of these lines, or `Infinity` without a line. */
export function edgeDistance(edges: Place[][], place: Place): number {
  let distances = edges.flatMap((edge) =>
    edge.slice(1).map((end, index) => segmentDistance(edge[index], end, place)),
  );
  return Math.min(...distances);
}

function segmentDistance(start: Place, end: Place, { x, y }: Place): number {
  let way = { x: end.x - start.x, y: end.y - start.y };
  let along = (x - start.x) * way.x + (y - start.y) * way.y;
  let squaredLength = way.x ** 2 + way.y ** 2;
  let part = squaredLength > 0 ? Math.min(1, Math.max(0, along / squaredLength)) : 0;
  return Math.hypot(start.x + part * way.x - x, start.y + part * way.y - y);
}
