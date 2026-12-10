/** A fixed height of the inspector sheet. The height does not depend on the sheet content. */
export type SheetSize = 'peek' | 'half' | 'full';

const SIZES: SheetSize[] = ['peek', 'half', 'full'];

/** The smallest height of the list at half, in CSS pixels. */
const MIN_HALF_LIST_HEIGHT = 140;

/** The part of the screen height that the sheet covers at half. */
const HALF_SCREEN_RATIO = 0.55;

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
