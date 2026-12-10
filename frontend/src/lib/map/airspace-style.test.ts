import type { ExpressionSpecification } from 'maplibre-gl';

import { expect, it } from 'vitest';

import {
  airspaceOutlineStyle,
  outlineCap,
  outlineColor,
  outlineDashArray,
  outlineOpacity,
  outlineWidth,
} from './airspace-style';

/** Evaluates a `match` expression on the `type` property, as MapLibre does. */
function evaluateMatch(expression: ExpressionSpecification, type: number): unknown {
  let [operator, input, ...branches] = expression as unknown[];
  expect([operator, input]).toEqual(['match', ['get', 'type']]);
  let fallback = branches.pop();
  for (let index = 0; index < branches.length; index += 2) {
    let labels = branches[index];
    if (Array.isArray(labels) ? labels.includes(type) : labels === type) {
      return branches[index + 1];
    }
  }
  return fallback;
}

it('gives the outline of the map layer for each airspace type', () => {
  for (let type = 0; type <= 40; type += 1) {
    let { color, width, opacity, dashes, cap } = airspaceOutlineStyle(type);
    expect([color, width, opacity, ['literal', dashes ?? [1, 0]], cap], `type ${type}`).toEqual(
      [outlineColor, outlineWidth, outlineOpacity, outlineDashArray, outlineCap].map((expression) =>
        evaluateMatch(expression, type),
      ),
    );
  }
});
