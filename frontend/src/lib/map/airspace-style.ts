import type { ExpressionSpecification } from 'maplibre-gl';

import {
  COLOR_BLUE_700,
  COLOR_GREEN_700,
  COLOR_RED_700,
  COLOR_SLATE_600,
  COLOR_SLATE_700,
  COLOR_YELLOW_600,
} from './colors.generated';

export const AIRSPACE_TYPE = {
  RESTRICTED: 1,
  DANGER: 2,
  PROHIBITED: 3,
  CONTROLLED_TOWER_REGION: 4,
  TRANSPONDER_MANDATORY_ZONE: 5,
  RADIO_MANDATORY_ZONE: 6,
  FLIGHT_INFORMATION_REGION: 10,
  UPPER_FLIGHT_INFORMATION_REGION: 11,
  AIRPORT_TRAFFIC_ZONE: 13,
  PROTECTED_AREA: 19,
  GLIDING_SECTOR: 21,
  TRAFFIC_INFORMATION_ZONE: 23,
  TRAFFIC_INFORMATION_AREA: 24,
  MILITARY_TRAINING_AREA: 25,
  LOW_ALTITUDE_OVERFLIGHT_RESTRICTION: 29,
  FIS_SECTOR: 33,
} as const;

export const restrictedTypes = [
  AIRSPACE_TYPE.RESTRICTED,
  AIRSPACE_TYPE.DANGER,
  AIRSPACE_TYPE.PROHIBITED,
  AIRSPACE_TYPE.LOW_ALTITUDE_OVERFLIGHT_RESTRICTION,
];
export const informationTypes = [
  AIRSPACE_TYPE.FLIGHT_INFORMATION_REGION,
  AIRSPACE_TYPE.UPPER_FLIGHT_INFORMATION_REGION,
  AIRSPACE_TYPE.FIS_SECTOR,
];

/** The outline color of each airspace type group. Other types use `DEFAULT_OUTLINE_COLOR`. */
const OUTLINE_COLORS: [types: number | number[], color: string][] = [
  [restrictedTypes, COLOR_RED_700],
  [AIRSPACE_TYPE.TRANSPONDER_MANDATORY_ZONE, COLOR_SLATE_700],
  [AIRSPACE_TYPE.GLIDING_SECTOR, COLOR_YELLOW_600],
  [AIRSPACE_TYPE.MILITARY_TRAINING_AREA, COLOR_SLATE_600],
  [[AIRSPACE_TYPE.PROTECTED_AREA, ...informationTypes], COLOR_GREEN_700],
];
const DEFAULT_OUTLINE_COLOR = COLOR_BLUE_700;

const [[firstTypes, firstColor], ...otherOutlineColors] = OUTLINE_COLORS;

/** Selects the outline color from the `type` property of an airspace feature. */
export const outlineColor: ExpressionSpecification = [
  'match',
  ['get', 'type'],
  firstTypes,
  firstColor,
  ...otherOutlineColors.flat(),
  DEFAULT_OUTLINE_COLOR,
];

/** Gives the outline color of an airspace type, as the map layer draws it. */
export function airspaceOutlineColor(type: number): string {
  let entry = OUTLINE_COLORS.find(([types]) =>
    Array.isArray(types) ? types.includes(type) : types === type,
  );
  return entry?.[1] ?? DEFAULT_OUTLINE_COLOR;
}
