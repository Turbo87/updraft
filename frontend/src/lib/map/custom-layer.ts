import type { CustomLayerInterface } from 'maplibre-gl';

import { onDestroy } from 'svelte';
import { getMapContext } from 'svelte-maplibre-gl';

/** Converts a `#rrggbb` color to an opaque GLSL color. */
export function glslColor(hex: string): string {
  let channels = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16) / 255);
  return `vec4(${channels.map((channel) => channel.toFixed(4)).join(', ')}, 1.0)`;
}

/**
 * Compiles a vertex shader and a fragment shader, and links them.
 *
 * Throws an error with the log of WebGL when the shaders do not compile or link. A lost WebGL
 * context is not an error, because the layer gets a new program together with the new context.
 */
export function createProgram(
  gl: WebGL2RenderingContext,
  vertexShader: string,
  fragmentShader: string,
): WebGLProgram {
  let program = gl.createProgram();
  let shaders = [
    [gl.VERTEX_SHADER, vertexShader],
    [gl.FRAGMENT_SHADER, fragmentShader],
  ] as const;
  for (let [type, source] of shaders) {
    let shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    gl.deleteShader(shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) {
    throw new Error(`Shaders do not link: ${gl.getProgramInfoLog(program)}`);
  }
  return program;
}

/**
 * Adds a custom layer to the map of a component, and removes it together with the component.
 *
 * Call this function while the component initializes. `beforeId` returns the layer above the new
 * layer, or `undefined` for the top of the map.
 *
 * MapLibre does not restore a custom layer after the loss of the WebGL context, so this function adds
 * it again for each new style.
 */
export function mountCustomLayer(layer: CustomLayerInterface, beforeId: () => string | undefined) {
  let mapContext = getMapContext();
  let { map } = mapContext;
  let removed = false;

  function addLayer() {
    // The component can disappear before the microtask runs. A layer without its component would
    // stay on the map and block the layer of the next component.
    if (!removed && !map?.getLayer(layer.id)) mapContext.addLayer(layer, beforeId());
  }

  // The other layer components also add their layers in a microtask that they request while they
  // initialize. The layers then have the order of the components.
  queueMicrotask(addLayer);
  map?.on('style.load', addLayer);
  onDestroy(() => {
    removed = true;
    map?.off('style.load', addLayer);
    mapContext.removeLayer(layer.id);
  });
}
