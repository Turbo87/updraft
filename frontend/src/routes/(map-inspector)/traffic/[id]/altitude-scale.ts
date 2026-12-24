/** The altitudes at the bottom, at the top, and at the horizontal lines of the graph. */
export type Scale = { low: number; high: number; lines: number[] };

/** The distances between two lines in the altitude unit of the pilot. */
const LINE_STEPS = [50, 100, 200, 300, 400, 500, 1000, 1500, 2000, 3000, 5000];
const MAX_LINES = 3;
/** The scale grows in steps of a quarter line, so that it keeps its limits for some time. */
const STEPS_PER_LINE = 4;
/** A smaller range would show the noise of level flight as climbs. */
const MIN_RANGE_METERS = 200;

/**
 * The ownship shows when both aircraft need at most 2 times the altitude range of the target. The
 * line of the target would become too flat with more. The ownship hides above 2.5 times this range,
 * so that it does not blink at the limit.
 */
const OWNSHIP_SHOW_FACTOR = 2;
const OWNSHIP_HIDE_FACTOR = 2.5;
/** The range of a target in level flight for this rule. */
const MIN_TARGET_RANGE_METERS = 150;

/**
 * The altitude scale of the graph.
 *
 * It depends on the previous scale, because the graph would jump with a new scale for each altitude.
 */
export class AltitudeScale {
  #scale: Scale | undefined;
  #showsOwnship = false;

  /**
   * Returns the scale in meters for the altitudes of the target and the ownship, and whether the
   * graph shows the ownship. `target` must not be empty.
   *
   * The lines have round values in the altitude unit of the pilot, and `unitsPerMeter` converts to
   * this unit.
   */
  update(
    target: number[],
    ownship: number[],
    unitsPerMeter: number,
  ): Scale & { showsOwnship: boolean } {
    let both = [...target, ...ownship];
    let factor = range(both) / Math.max(range(target), MIN_TARGET_RANGE_METERS);
    let limit = this.#showsOwnship ? OWNSHIP_HIDE_FACTOR : OWNSHIP_SHOW_FACTOR;
    let showsOwnship = ownship.length > 0 && factor <= limit;
    this.#showsOwnship = showsOwnship;

    let altitudes = showsOwnship ? both : target;
    let lowest = Math.min(...altitudes) * unitsPerMeter;
    let highest = Math.max(...altitudes) * unitsPerMeter;
    let minRange = MIN_RANGE_METERS * unitsPerMeter;
    let scale = this.#scale;
    let fits =
      scale &&
      lowest >= scale.low &&
      highest <= scale.high &&
      Math.max(highest - lowest, minRange) >= (scale.high - scale.low) / 2;
    if (!scale || !fits) scale = fittingScale(lowest, highest, minRange);
    this.#scale = scale;

    let { low, high, lines } = scale;
    return {
      low: low / unitsPerMeter,
      high: high / unitsPerMeter,
      lines: lines.map((line) => line / unitsPerMeter),
      showsOwnship,
    };
  }
}

function range(altitudes: number[]): number {
  return Math.max(...altitudes) - Math.min(...altitudes);
}

/** Returns the scale with the smallest distance between its lines. All values have the same unit. */
function fittingScale(lowest: number, highest: number, minRange: number): Scale {
  let range = highest - lowest;
  let padding = Math.max(range * 0.08, (minRange - range) / 2);
  let scales = LINE_STEPS.map((step) => scaleWithStep(lowest - padding, highest + padding, step));
  return scales.find(({ lines }) => lines.length <= MAX_LINES) ?? scales.at(-1)!;
}

function scaleWithStep(lowest: number, highest: number, step: number): Scale {
  let snap = step / STEPS_PER_LINE;
  let low = Math.floor(lowest / snap) * snap;
  let high = Math.ceil(highest / snap) * snap;
  // The label of a line at the bottom would touch the times below the graph.
  let margin = (high - low) * 0.06;
  let lines = [];
  let first = Math.ceil((low + margin) / step) * step;
  for (let line = first; line <= high - margin; line += step) lines.push(line);
  return { low, high, lines };
}
