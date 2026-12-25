import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';

import {
  COLOR_CYAN_200,
  COLOR_EMERALD_300,
  COLOR_ORANGE_300,
  COLOR_PINK_300,
  COLOR_RED_400,
  COLOR_SLATE_400,
  COLOR_VIOLET_300,
  COLOR_WHITE,
  COLOR_YELLOW_200,
} from './map/colors.generated.js';

/**
 * The ring colors of the buddies, in the order in which the app offers them.
 *
 * The rings need a dark edge, because the light colors have little contrast with the map.
 */
export const BUDDY_COLORS: Record<BuddyColor, string> = {
  green: COLOR_EMERALD_300,
  // The palette has no pale blue that is different enough from the light blue of sink.
  blue: '#4a6fc4',
  yellow: COLOR_YELLOW_200,
  violet: COLOR_VIOLET_300,
  pink: COLOR_PINK_300,
  cyan: COLOR_CYAN_200,
  white: COLOR_WHITE,
  grey: COLOR_SLATE_400,
  peach: COLOR_ORANGE_300,
  red: COLOR_RED_400,
};

/**
 * The ring colors while a warning needs the attention of the pilot. They have 40% of the chroma of
 * `BUDDY_COLORS`, measured in OKLCH, and the same lightness.
 */
export const MUTED_BUDDY_COLORS: Record<BuddyColor, string> = {
  green: '#aad8c3',
  blue: '#637395',
  yellow: '#f4efc7',
  violet: '#c2bcda',
  pink: '#ddb9cb',
  cyan: '#ccebee',
  white: COLOR_WHITE,
  grey: '#99a0aa',
  peach: '#dfc3a6',
  red: '#ca8d8a',
};

export const BUDDY_COLOR_NAMES = Object.keys(BUDDY_COLORS) as BuddyColor[];
