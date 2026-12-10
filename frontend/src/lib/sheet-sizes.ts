/** A fixed height of `ResizableSheet` in portrait. The height does not depend on the sheet content. */
export type SheetSize = 'peek' | 'half' | 'full';

const SIZES: SheetSize[] = ['peek', 'half', 'full'];

/** The smallest height of the list at half, in CSS pixels. */
const MIN_HALF_LIST_HEIGHT = 140;

/** The part of the screen height that the sheet covers at half. */
const HALF_SCREEN_RATIO = 0.55;

/** The drag distance in CSS pixels that always moves the sheet to the next size. */
const DELIBERATE_DRAG = 40;

/** The space that the sheet uses in CSS pixels. */
type SheetSpace = {
  /** The height of the screen. */
  screen: number;
  /** The largest height of the sheet. */
  limit: number;
  /** The height of the sheet header and the action bar. */
  chrome: number;
};

/**
 * Calculates the height of each sheet size in CSS pixels.
 *
 * Peek shows only the header and the action bar. No height is larger than
 * `limit`.
 */
export function sheetHeights({ screen, limit, chrome }: SheetSpace): Record<SheetSize, number> {
  let half = Math.max(chrome + MIN_HALF_LIST_HEIGHT, Math.round(screen * HALF_SCREEN_RATIO));
  return {
    peek: Math.min(chrome, limit),
    half: Math.min(half, limit),
    full: limit,
  };
}

/** Gives the size after `size` for a tap on the grabber. Full goes back to peek. */
export function nextSheetSize(size: SheetSize): SheetSize {
  return SIZES[(SIZES.indexOf(size) + 1) % SIZES.length];
}

/**
 * Gives the size that the sheet settles at when the user releases a drag at
 * `height`, in CSS pixels.
 *
 * The sheet settles at the size nearest to `height`. A drag of more than
 * 40 pixels always leaves the start size in the drag direction, so a short
 * flick changes the size.
 */
export function settledSheetSize(
  heights: Record<SheetSize, number>,
  start: SheetSize,
  height: number,
): SheetSize {
  let nearest = SIZES.reduce((best, size) =>
    Math.abs(heights[size] - height) < Math.abs(heights[best] - height) ? size : best,
  );
  let moved = height - heights[start];
  if (nearest !== start || Math.abs(moved) <= DELIBERATE_DRAG) return nearest;
  return adjacentSheetSize(start, moved > 0 ? 1 : -1);
}

/**
 * Gives the next larger size for `1` and the next smaller size for `-1`.
 * Full and peek have no larger and no smaller size, and stay the same.
 */
export function adjacentSheetSize(size: SheetSize, direction: 1 | -1): SheetSize {
  let index = SIZES.indexOf(size) + direction;
  return SIZES[Math.min(SIZES.length - 1, Math.max(0, index))];
}
