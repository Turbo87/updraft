import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';
import type { SheetSize } from '#lib/sheet-sizes.js';
import type { InspectionArrivals } from './nearby/[latitude]/[longitude]/arrivals.svelte';
import type { MapInspection } from './nearby/[latitude]/[longitude]/inspection.svelte';
import type { PositionInspector } from './nearby/[latitude]/[longitude]/position-inspection.svelte';

import { createContext } from 'svelte';

/**
 * The state of the map inspector, which the layout of the route group owns.
 *
 * Each page in the group renders its own `MapSheet` and connects it to
 * this state.
 */
export type MapInspector = {
  /** The size of the sheet. */
  size: SheetSize;
  /** The scroll position of the list on the nearby page, in CSS pixels. */
  listScrollTop: number;
  /** The header height of the nearby page while the header is not compact, in CSS pixels. */
  listExpandedHeaderHeight: number;
  /**
   * The position of the last nearby page. `null` before the first one, and for
   * invalid route coordinates.
   */
  readonly position: LatLon | null;
  /** The terrain and the glide at the selected position. */
  readonly positionInspector: PositionInspector;
  /** The map features at the selected position. */
  readonly inspection: MapInspection;
  /** The arrivals at the landable waypoints in `inspection`. */
  readonly arrivals: InspectionArrivals;
  /**
   * The engine run whose details are open, also after the pilot removed it. It is `undefined` when the
   * flight recording has no such run any more, for example after a seek of the replay.
   */
  readonly engineRun: TrailEngineRun | undefined;
  /** The index in the task of the area whose details are open. `null` when the open task has no such area. */
  readonly areaIndex: number | null;
  /** The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
  readonly inset: { bottom: number; left: number };
  /** Sets `inset`. */
  readonly setInset: (inset: { bottom: number; left: number }) => void;
  /**
   * Stops the fit of the camera to the open details until the next ones open. The map then stays in place when the
   * height of the sheet changes.
   */
  readonly keepCamera: () => void;
  /**
   * Fits the camera to the open details again after a touch that stopped this movement. It has no effect after
   * `keepCamera()`, and after the user moved the map.
   */
  readonly continueFit: () => void;
};

export const [getMapInspector, setMapInspector] = createContext<MapInspector>();
