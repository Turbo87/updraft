import type { AltitudeChange } from './altitude-changes';

/** A position in CSS pixels from the top left corner of the plot. */
export type Point = { x: number; y: number };

/** The part of the altitude graph that has the labels. All lengths are in CSS pixels. */
export type Plot = {
  width: number;
  height: number;
  /** Returns the horizontal position of a time. */
  x: (milliseconds: number) => number;
  /** The line of the target from left to right, also across the gaps. */
  target: readonly Point[];
  /** The line of the ownship. It is empty while the graph hides this line. */
  ownship: readonly Point[];
  labelWidth: number;
  /** The height of a label with a gain. A label without a gain has half of it. */
  labelHeight: number;
};

/** The label of a climb or glide below the line of the target. */
export type ChangeLabel = {
  change: AltitudeChange;
  /** The time at the center of the label, so that the label moves with the time axis. */
  center: number;
  /** The distance from the top of the plot in CSS pixels. */
  top: number;
  /** Whether a climb has the space for its gain. */
  withGain: boolean;
};

type Box = { left: number; right: number; top: number; bottom: number };

/** A label can be a bit wider than its climb or glide. */
const MIN_WIDTH_FACTOR = 0.8;

/**
 * The places of the label center in the order of preference. 0 is the low end of the climb or glide,
 * and 1 is the high end, where the space below the line is highest.
 */
const PLACES = [0.5, 0.6, 0.7, 0.8, 0.9, 1, 0.4, 0.3, 0.2, 0.1, 0];

/**
 * The distance to the lines. A placed label keeps its place down to the smaller distance, so that
 * small changes of the lines do not move it.
 */
const DISTANCE = 5;
const MIN_DISTANCE = 2;

/**
 * Places the labels of the climbs and glides in the altitude graph.
 *
 * The labels depend on the previous labels, because they would jump with each new altitude
 * otherwise. A label gets another place only when something would touch it, or when a climb gets the
 * space for its gain.
 */
export class ChangeLabels {
  #labels: ChangeLabel[] = [];

  /** Returns the labels. A climb or glide without enough space for a label has none. */
  update(changes: readonly AltitudeChange[], plot: Plot): ChangeLabel[] {
    let labels: ChangeLabel[] = [];
    let climbsFirst = changes
      .filter(({ from, to }) => plot.x(to) - plot.x(from) >= MIN_WIDTH_FACTOR * plot.labelWidth)
      .sort((a, b) => Number(b.meters > 0) - Number(a.meters > 0));

    for (let change of climbsFirst) {
      let previous = this.#labels.find((label) => isSameChange(label.change, change));
      let label = previous && { ...previous, change };
      if (label && isFree(label, plot, labels, MIN_DISTANCE)) labels.push(label);
    }

    for (let change of climbsFirst) {
      let current = labels.find((label) => label.change === change);
      let isClimb = change.meters > 0;
      if (current && (current.withGain || !isClimb)) continue;
      let others = labels.filter((label) => label !== current);
      let withGain = isClimb ? findPlace(change, true, plot, others) : undefined;
      let label = withGain ?? current ?? findPlace(change, false, plot, others);
      labels = label ? [...others, label] : others;
    }

    this.#labels = labels;
    return labels;
  }
}

/** The start or the end of the same climb or glide can move with new altitudes. */
function isSameChange(a: AltitudeChange, b: AltitudeChange): boolean {
  return a.meters > 0 === b.meters > 0 && a.from < b.to && b.from < a.to;
}

function findPlace(
  change: AltitudeChange,
  withGain: boolean,
  plot: Plot,
  labels: ChangeLabel[],
): ChangeLabel | undefined {
  let { from, to, meters } = change;
  for (let place of PLACES) {
    let center = meters > 0 ? from + (to - from) * place : to - (to - from) * place;
    let label = { change, center, top: 0, withGain };
    let { left, right, bottom: height } = labelBox(label, plot);
    label.top = verticalRange(plot.target, left, right).bottom + DISTANCE;
    let ownship = verticalRange(plot.ownship, left, right);
    let isCovered =
      ownship.top < label.top + height + DISTANCE && ownship.bottom > label.top - DISTANCE;
    if (isCovered) label.top = ownship.bottom + DISTANCE;
    if (isFree(label, plot, labels, DISTANCE)) return label;
  }
  return undefined;
}

/** Tells whether the label is in its climb or glide and in the plot, and touches nothing there. */
function isFree(label: ChangeLabel, plot: Plot, labels: ChangeLabel[], distance: number): boolean {
  let { change, center } = label;
  let { left, right, top, bottom } = labelBox(label, plot);
  let ownship = verticalRange(plot.ownship, left, right);
  return (
    center >= change.from &&
    center <= change.to &&
    left >= 0 &&
    right <= plot.width &&
    bottom <= plot.height &&
    verticalRange(plot.target, left, right).bottom + distance <= top &&
    (ownship.bottom + distance <= top || ownship.top - distance >= bottom) &&
    labels.every((other) => {
      let box = labelBox(other, plot);
      return box.right <= left || box.left >= right || box.bottom <= top || box.top >= bottom;
    })
  );
}

function labelBox({ center, top, withGain }: ChangeLabel, plot: Plot): Box {
  let left = plot.x(center) - plot.labelWidth / 2;
  let height = withGain ? plot.labelHeight : plot.labelHeight / 2;
  return { left, right: left + plot.labelWidth, top, bottom: top + height };
}

/** Returns the highest and the lowest position of a line between two horizontal positions. */
function verticalRange(line: readonly Point[], left: number, right: number) {
  let top = Infinity;
  let bottom = -Infinity;
  for (let index = 1; index < line.length; index++) {
    let [from, to] = [line[index - 1]!, line[index]!];
    if (to.x < left || from.x > right) continue;
    let slope = (to.y - from.y) / (to.x - from.x || 1);
    for (let x of [Math.max(from.x, left), Math.min(to.x, right)]) {
      let y = from.y + (x - from.x) * slope;
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
  }
  return { top, bottom };
}
