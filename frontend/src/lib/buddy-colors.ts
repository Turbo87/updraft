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

export const BUDDY_COLOR_NAMES = Object.keys(BUDDY_COLORS) as BuddyColor[];
