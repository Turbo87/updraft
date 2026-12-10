import type { ExpressionInputType, ExpressionSpecification } from 'maplibre-gl';

import {
  COLOR_BLUE_600,
  COLOR_BLUE_700,
  COLOR_GREEN_700,
  COLOR_RED_600,
  COLOR_RED_700,
  COLOR_SLATE_600,
  COLOR_SLATE_700,
  COLOR_YELLOW_400,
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

/** Airspace types with a blue dashed outline and a blue band. */
export const blueZoneTypes = [
  AIRSPACE_TYPE.RADIO_MANDATORY_ZONE,
  AIRSPACE_TYPE.AIRPORT_TRAFFIC_ZONE,
  AIRSPACE_TYPE.TRAFFIC_INFORMATION_ZONE,
  AIRSPACE_TYPE.TRAFFIC_INFORMATION_AREA,
];
/** Airspace types with a band below the bands of the other airspaces. */
export const zoneBandTypes = [
  AIRSPACE_TYPE.CONTROLLED_TOWER_REGION,
  AIRSPACE_TYPE.GLIDING_SECTOR,
  ...blueZoneTypes,
  AIRSPACE_TYPE.MILITARY_TRAINING_AREA,
];
/** Airspace types with a band above the bands of the other airspaces. */
export const restrictedBandTypes = [...restrictedTypes, AIRSPACE_TYPE.PROTECTED_AREA];
/** Airspace types with a band. */
const bandTypes: number[] = [...zoneBandTypes, ...restrictedBandTypes];
/** The ICAO classes A to D. Airspaces of these classes have a band. */
const BAND_ICAO_CLASSES = [0, 1, 2, 3];
/** Airspace types with a dotted outline. */
export const dottedTypes = [AIRSPACE_TYPE.FIS_SECTOR, AIRSPACE_TYPE.MILITARY_TRAINING_AREA];
/** Airspace types with a long-dashed outline. */
export const longDashTypes = [...restrictedTypes, AIRSPACE_TYPE.CONTROLLED_TOWER_REGION];

/**
 * A value for each group of airspace types. The first group that contains a
 * type gives its value.
 */
type TypeValues<T> = [types: number | number[], value: T][];

/** Gives the value of the first group that contains `type`. */
function valueOfType<T>(values: TypeValues<T>, type: number): T | undefined {
  let entry = values.find(([types]) =>
    Array.isArray(types) ? types.includes(type) : types === type,
  );
  return entry?.[1];
}

/**
 * Builds a `match` expression on the `type` property of an airspace feature.
 * Types in no group give `fallback`.
 */
function matchType(
  values: TypeValues<ExpressionInputType | ExpressionSpecification>,
  fallback: ExpressionInputType | ExpressionSpecification,
): ExpressionSpecification {
  let [[firstTypes, firstValue], ...otherValues] = values;
  return ['match', ['get', 'type'], firstTypes, firstValue, ...otherValues.flat(), fallback];
}

/** The outline color of each airspace type group. Other types use `DEFAULT_OUTLINE_COLOR`. */
const OUTLINE_COLORS: TypeValues<string> = [
  [restrictedTypes, COLOR_RED_700],
  [AIRSPACE_TYPE.TRANSPONDER_MANDATORY_ZONE, COLOR_SLATE_700],
  [AIRSPACE_TYPE.GLIDING_SECTOR, COLOR_YELLOW_600],
  [AIRSPACE_TYPE.MILITARY_TRAINING_AREA, COLOR_SLATE_600],
  [[AIRSPACE_TYPE.PROTECTED_AREA, ...informationTypes], COLOR_GREEN_700],
];
const DEFAULT_OUTLINE_COLOR = COLOR_BLUE_700;

/**
 * The outline dash pattern of each airspace type group, in multiples of the
 * line width. Other types have a solid outline.
 */
const OUTLINE_DASHES: TypeValues<number[]> = [
  [dottedTypes, [0, 3]],
  [AIRSPACE_TYPE.TRANSPONDER_MANDATORY_ZONE, [4, 3, 1, 3]],
  [blueZoneTypes, [3, 3]],
  [longDashTypes, [4, 3]],
];

/** The outline width in pixels of each airspace type group. Others use `DEFAULT_OUTLINE_WIDTH`. */
const OUTLINE_WIDTHS: TypeValues<number> = [[informationTypes, 1.5]];
const DEFAULT_OUTLINE_WIDTH = 2;

/** The outline opacity of each airspace type group. Other types have an opaque outline. */
const OUTLINE_OPACITIES: TypeValues<number> = [[AIRSPACE_TYPE.GLIDING_SECTOR, 0.8]];

/** The line cap of each airspace type group. Other types use a butt cap. */
const OUTLINE_CAPS: TypeValues<OutlineCap> = [[dottedTypes, 'round']];

/** The band color of each airspace type group. Other types use their outline color. */
const BAND_COLORS: TypeValues<string> = [
  [AIRSPACE_TYPE.CONTROLLED_TOWER_REGION, COLOR_RED_600],
  [AIRSPACE_TYPE.GLIDING_SECTOR, COLOR_YELLOW_400],
  [blueZoneTypes, COLOR_BLUE_600],
];

/** The band opacity of each airspace type group. Other types use `DEFAULT_BAND_OPACITY`. */
const BAND_OPACITIES: TypeValues<number> = [[AIRSPACE_TYPE.GLIDING_SECTOR, 0.25]];
const DEFAULT_BAND_OPACITY = 0.2;

/** Selects the outline color from the `type` property of an airspace feature. */
export const outlineColor = matchType(OUTLINE_COLORS, DEFAULT_OUTLINE_COLOR);

/** Selects the outline width in pixels from the `type` property of an airspace feature. */
export const outlineWidth = matchType(OUTLINE_WIDTHS, DEFAULT_OUTLINE_WIDTH);

/** Selects the outline opacity from the `type` property of an airspace feature. */
export const outlineOpacity = matchType(OUTLINE_OPACITIES, 1);

/** Selects the outline dash pattern from the `type` property of an airspace feature. */
export const outlineDashArray = matchType(
  OUTLINE_DASHES.map(([types, dashes]) => [types, ['literal', dashes]]),
  ['literal', [1, 0]],
);

/** Selects the outline line cap from the `type` property of an airspace feature. */
export const outlineCap = matchType(OUTLINE_CAPS, 'butt');

/** Selects the airspace features that have a band. */
export const hasBand: ExpressionSpecification = [
  'any',
  ['in', ['get', 'type'], ['literal', bandTypes]],
  ['in', ['get', 'icaoClass'], ['literal', BAND_ICAO_CLASSES]],
];

/** Selects the band color from the `type` property of an airspace feature. */
export const bandColor = matchType(BAND_COLORS, outlineColor);

/** Selects the band opacity from the `type` property of an airspace feature. */
export const bandOpacity = matchType(BAND_OPACITIES, DEFAULT_BAND_OPACITY);

/** The line cap at the ends of the dashes of an outline. */
type OutlineCap = 'butt' | 'round';

/** The outline of an airspace on the map. */
export type AirspaceOutlineStyle = {
  color: string;
  /** The line width, in pixels. */
  width: number;
  opacity: number;
  /** The dash pattern, in multiples of the line width. A solid outline has no pattern. */
  dashes: number[] | undefined;
  cap: OutlineCap;
};

/** Gives the outline of an airspace type, as the map layer draws it. */
export function airspaceOutlineStyle(type: number): AirspaceOutlineStyle {
  return {
    color: valueOfType(OUTLINE_COLORS, type) ?? DEFAULT_OUTLINE_COLOR,
    width: valueOfType(OUTLINE_WIDTHS, type) ?? DEFAULT_OUTLINE_WIDTH,
    opacity: valueOfType(OUTLINE_OPACITIES, type) ?? 1,
    dashes: valueOfType(OUTLINE_DASHES, type),
    cap: valueOfType(OUTLINE_CAPS, type) ?? 'butt',
  };
}

/** The band of an airspace on the map. */
export type AirspaceBand = {
  color: string;
  opacity: number;
};

/**
 * Gives the band of an airspace, as the map layer draws it. Airspaces without a
 * band on the map give `null`.
 */
export function airspaceBand(type: number, icaoClass: number): AirspaceBand | null {
  if (!bandTypes.includes(type) && !BAND_ICAO_CLASSES.includes(icaoClass)) return null;

  return {
    color: valueOfType(BAND_COLORS, type) ?? airspaceOutlineStyle(type).color,
    opacity: valueOfType(BAND_OPACITIES, type) ?? DEFAULT_BAND_OPACITY,
  };
}
