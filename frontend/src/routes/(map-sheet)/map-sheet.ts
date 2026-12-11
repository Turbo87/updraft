import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { SheetSize } from '#lib/sheet-sizes.js';
import type { InspectionArrivals } from './nearby/[latitude]/[longitude]/arrivals.svelte';
import type { MapInspection } from './nearby/[latitude]/[longitude]/inspection.svelte';
import type { PositionInspector } from './nearby/[latitude]/[longitude]/position-inspection.svelte';

import { createContext } from 'svelte';

/**
 * The state of the map sheet, which the layout of the route group owns.
 *
 * Each page in the group renders its own `ResizableSheet` and connects it to
 * this state.
 */
export type MapSheet = {
  /** The size of the sheet. */
  size: SheetSize;
  /** The selected position, or `null` for invalid route coordinates. */
  readonly position: LatLon | null;
  /** The terrain and the glide at the selected position. */
  readonly positionInspector: PositionInspector;
  /** The map features at the selected position. */
  readonly inspection: MapInspection;
  /** The arrivals at the landable waypoints in `inspection`. */
  readonly arrivals: InspectionArrivals;
  /** Sets the screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
  readonly setInset: (inset: { bottom: number; left: number }) => void;
  /**
   * Returns to the map without a new history entry, so that Back does not open
   * the sheet again.
   */
  readonly returnToMap: () => Promise<void>;
};

export const [getMapSheet, setMapSheet] = createContext<MapSheet>();
