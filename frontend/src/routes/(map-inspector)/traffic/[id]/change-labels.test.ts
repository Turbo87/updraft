import type { AltitudeChange } from './altitude-changes';
import type { Plot, Point } from './change-labels';

import { describe, expect, it } from 'vitest';

import { ChangeLabels } from './change-labels';

/** The lines have one point for each pixel, and a pixel is 1 second. */
function plot(target: number[], overrides: Partial<Plot> = {}): Plot {
  let x = (milliseconds: number) => milliseconds / 1000;
  let size = { width: 300, height: 100, labelWidth: 40, labelHeight: 30 };
  return { ...size, x, target: line(target), ownship: [], ...overrides };
}

/** Returns a line through these vertical positions, which have the same distance. */
function line(positions: number[]): Point[] {
  return positions.map((y, index) => ({ x: (300 * index) / (positions.length - 1), y }));
}

function change(from: number, to: number, meters: number): AltitudeChange {
  return { from: from * 1000, to: to * 1000, meters };
}

/** Returns the center and the top of each label, and whether it has the gain. */
function read(labels: ChangeLabels, changes: AltitudeChange[], plot: Plot) {
  return labels
    .update(changes, plot)
    .map(({ center, top, withGain }) => [plot.x(center), top, withGain]);
}

const climb = change(0, 300, 500);
const glide = change(0, 300, -500);

describe('the place of a label', () => {
  it('is below the middle of the climb or glide', () => {
    expect(read(new ChangeLabels(), [climb], plot([50, 20]))).toEqual([[150, 42, true]]);
    expect(read(new ChangeLabels(), [glide], plot([20, 50]))).toEqual([[150, 42, false]]);
  });

  it('is at the high end when there is no space in the middle', () => {
    expect(read(new ChangeLabels(), [climb], plot([95, 35]))).toEqual([[180, 68, true]]);
    expect(read(new ChangeLabels(), [glide], plot([35, 125]))).toEqual([[120, 82, false]]);
  });

  it('is below a line of the ownship that would go through the label', () => {
    let ownship = line([50, 50]);
    expect(read(new ChangeLabels(), [climb], plot([20, 20], { ownship }))).toEqual([
      [150, 55, true],
    ]);
  });

  it('stays in the plot', () => {
    expect(read(new ChangeLabels(), [change(0, 34, -80)], plot([20, 20]))).toEqual([
      [20.4, 25, false],
    ]);
    expect(read(new ChangeLabels(), [change(266, 300, 80)], plot([20, 20]))).toEqual([
      [279.6, 25, true],
    ]);
  });
});

it('has no label for a climb that is too short for it', () => {
  expect(read(new ChangeLabels(), [change(0, 31, 80)], plot([20, 20]))).toEqual([]);
  expect(read(new ChangeLabels(), [change(100, 132, 80)], plot([20, 20]))).toHaveLength(1);
});

it('shows the gain only where there is space', () => {
  expect(read(new ChangeLabels(), [climb], plot([70, 70]))).toEqual([[150, 75, false]]);
  expect(read(new ChangeLabels(), [climb], plot([85, 85]))).toEqual([]);
});

it('gives the climbs the best places, and the glides a place beside them', () => {
  let changes = [change(100, 160, -80), change(130, 190, 80)];

  expect(read(new ChangeLabels(), changes, plot([20, 20]))).toEqual([
    [160, 25, true],
    [118, 25, false],
  ]);
});

describe('an update', () => {
  /** Returns a plot in which all times are 1 second older for each second. */
  function later(seconds: number, target: number[], overrides: Partial<Plot> = {}): Plot {
    return plot(target, { x: (milliseconds) => milliseconds / 1000 - seconds, ...overrides });
  }

  it('moves the label only with the time axis', () => {
    let labels = new ChangeLabels();
    expect(read(labels, [climb], plot([50, 20]))).toEqual([[150, 42, true]]);

    expect(read(labels, [change(5, 340, 550)], later(5, [48, 18]))).toEqual([[145, 42, true]]);
  });

  it('gives a label a new place when a line would touch it', () => {
    let labels = new ChangeLabels();
    labels.update([climb], plot([20, 20]));

    expect(read(labels, [climb], plot([22, 22]))).toEqual([[150, 25, true]]);
    expect(read(labels, [climb], plot([24, 24]))).toEqual([[150, 29, true]]);
  });

  it('gives a label a new place at the edge of the plot', () => {
    let labels = new ChangeLabels();
    labels.update([climb], plot([20, 20]));

    expect(read(labels, [climb], later(130, [20, 20]))).toEqual([[20, 25, true]]);
    let remaining = change(131, 300, 300);
    expect(read(labels, [remaining], later(131, [20, 20]))).toEqual([[84.5, 25, true]]);
  });

  it('adds the gain as soon as there is space', () => {
    let labels = new ChangeLabels();
    expect(read(labels, [climb], plot([70, 70]))).toEqual([[150, 75, false]]);

    expect(read(labels, [climb], plot([60, 60]))).toEqual([[150, 65, true]]);
  });

  it('keeps the place of a glide when a climb gets its first label', () => {
    let labels = new ChangeLabels();
    let glide = change(100, 150, -80);
    expect(read(labels, [glide], plot([20, 20]))).toEqual([[125, 25, false]]);

    expect(read(labels, [glide, change(110, 200, 80)], plot([20, 20]))).toEqual([
      [125, 25, false],
      [173, 25, true],
    ]);
  });

  it('gives a glide a new place when the label of a climb moves to it', () => {
    let labels = new ChangeLabels();
    let changes = [change(100, 160, -80), change(150, 230, 80)];
    let [climbLabel, glideLabel] = read(labels, changes, plot([20, 20]));
    expect([climbLabel, glideLabel]).toEqual([
      [190, 25, true],
      [130, 25, false],
    ]);

    expect(read(labels, changes, plot([20, 20], { labelWidth: 62 }))).toEqual([
      [190, 25, true],
      [124, 25, false],
    ]);
  });
});
