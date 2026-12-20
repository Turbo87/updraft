import type { PastWeatherImage, WeatherLayerStatus } from '#lib/client/index.js';

/** The time between two images that the pilot can select, as in the shell. */
const INTERVAL_MS = 10 * 60_000;
/** The newest images and the 2 hours before them. */
const MAX_TIMES = 13;

/** Returns the images of a layer that the pilot can select, the oldest one first. */
export function selectableImages({ image, pastImages }: WeatherLayerStatus): PastWeatherImage[] {
  return image ? [...pastImages, { ...image, gaps: null }] : [];
}

/**
 * Returns the positions of the slider in Unix milliseconds, the oldest one first.
 *
 * `layers` contains the selectable images of each visible layer. The last position is the time of
 * the newest image of all layers. The other ones are the full 10 minutes before it.
 */
export function selectableTimes(layers: PastWeatherImage[][]): number[] {
  let times = layers.flat().map((image) => image.unixMilliseconds);
  let newest = Math.max(...times);
  let positions = times.filter((time) => time === newest || time % INTERVAL_MS === 0);
  return [...new Set(positions)].sort((a, b) => a - b).slice(-MAX_TIMES);
}

/**
 * Returns the image that a layer shows, or `undefined` without any image.
 *
 * `selected` is a time in Unix milliseconds, or `null` for the newest image. If the layer has no
 * image of this time yet, this is its newest image. After the selected image has left the range,
 * this is the oldest one, as in the shell.
 */
export function shownImage(
  images: PastWeatherImage[],
  selected: number | null,
): PastWeatherImage | undefined {
  let past = images.find((image) => selected !== null && image.unixMilliseconds >= selected);
  return past ?? images.at(-1);
}
