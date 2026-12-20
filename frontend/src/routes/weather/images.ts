import type { PastSatelliteImage, SatelliteStatus } from '#lib/client/index.js';

/** Returns the images that the pilot can select, the oldest one first. */
export function selectableImages({ image, pastImages }: SatelliteStatus): PastSatelliteImage[] {
  return image ? [...pastImages, { ...image, gaps: null }] : [];
}

/**
 * Returns the image that the view shows, or `undefined` without any image.
 *
 * `selected` is the time of a past image in Unix milliseconds, or `null` for the newest image. After
 * the selected image has left the range, this is the oldest one, as in the shell.
 */
export function shownImage(
  images: PastSatelliteImage[],
  selected: number | null,
): PastSatelliteImage | undefined {
  let past = images.find((image) => selected !== null && image.unixMilliseconds >= selected);
  return past ?? images.at(-1);
}
