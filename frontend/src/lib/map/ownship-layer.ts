import type {
  CustomLayerInterface,
  CustomRenderMethodInput,
  Map as MapLibreMap,
  StyleImage,
} from 'maplibre-gl';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { MercatorCoordinate } from 'maplibre-gl';

import { COLOR_EMERALD_300, COLOR_SLATE_900 } from './colors.generated';
import { positionCoordinates } from './ownship';

const ICON = 'updraft-sdf:glider';

/**
 * The size of the symbol relative to the icon.
 *
 * At this size, the ownship is larger than traffic without a warning. From zoom level 10, traffic
 * with a warning is as large as the ownship.
 */
const ICON_SIZE = 0.75;

/** Converts a `#rrggbb` color to an opaque GLSL color. */
function glslColor(hex: string): string {
  let channels = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16) / 255);
  return `vec4(${channels.map((channel) => channel.toFixed(4)).join(', ')}, 1.0)`;
}

/** Draws a quad. The corners are in clip space, in the order of a triangle strip. */
const VERTEX_SHADER = `#version 300 es
uniform vec4 u_corners[4];
out vec2 v_icon_position;
out float v_distance;

void main() {
  gl_Position = u_corners[gl_VertexID];
  v_icon_position = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  v_distance = gl_Position.w;
}`;

/**
 * Draws the fill and the outline of the icon like the `symbol_sdf` shader of MapLibre.
 *
 * The alpha channel of the icon is a signed distance field: 0.75 is the edge of the shape, and
 * the value falls by 1/8 for each pixel outside of it. The outline is 1.5 pixels wide.
 */
const FRAGMENT_SHADER = `#version 300 es
precision highp float;
uniform sampler2D u_icon;
uniform float u_size;
uniform float u_blur;
in vec2 v_icon_position;
in float v_distance;
out vec4 color;

void main() {
  float field = texture(u_icon, v_icon_position).a;
  float blur = u_blur * v_distance / u_size;
  float outline_edge = (6.0 - 1.5 / u_size) / 8.0;
  float fill = smoothstep(0.75 - blur, 0.75 + blur, field);
  float outline = min(
    smoothstep(outline_edge - blur, outline_edge + blur, field),
    1.0 - smoothstep(0.75, 0.75 + 2.0 * blur, field)
  );
  color = fill * ${glslColor(COLOR_EMERALD_300)}
    + (1.0 - fill) * outline * ${glslColor(COLOR_SLATE_900)};
}`;

/** Uploads an icon, and leaves the texture bound to the active texture unit. */
function createIconTexture(gl: WebGL2RenderingContext, icon: StyleImage['data']): WebGLTexture {
  let texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  let pixels = new Uint8Array(icon.data.buffer, icon.data.byteOffset, icon.data.byteLength);
  let { width, height } = icon;
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return texture;
}

/**
 * Draws the ownship symbol in the same frame as the camera movement that follows it.
 *
 * A MapLibre symbol layer is the better choice in general, because it needs no shader and works
 * with `queryRenderedFeatures()`. But MapLibre passes new data of a GeoJSON source through a
 * worker, while `jumpTo()` moves the camera in the next frame. The symbol then lags behind the
 * camera for one or more frames, and jumps out of the center of the map in follow mode. The
 * offset grows with the distance that the ownship moves in each frame.
 *
 * Replace this class with a symbol layer when MapLibre can move a symbol without the worker.
 * These alternatives do not work as well:
 *
 * - An image source also moves without the worker. But MapLibre aligns raster layers to whole
 *   pixels, so the symbol trembles while the map moves.
 * - A `Marker` is an HTML element. It is always above all map layers, and the browser can show it
 *   one frame before or after the map.
 * - A camera that waits for the worker, or an `icon-translate` that corrects the offset, still
 *   shows the symbol in the wrong place in some frames.
 *
 * MapLibre does not restore a custom layer after the loss of the WebGL context. The owner of the
 * layer must add it to the map again.
 */
export class OwnshipLayer implements CustomLayerInterface {
  readonly id = 'ownship-symbol';
  readonly type = 'custom';

  /** The drawn position, or `null` before the first call of `move()`. */
  position: LatLon | null = null;
  #trackDegrees = 0;
  #map: MapLibreMap | null = null;
  #program: WebGLProgram | null = null;
  #texture: WebGLTexture | null = null;

  /** Draws the symbol at this position from the next frame of the map on. */
  move(position: LatLon, trackDegrees: number) {
    this.position = position;
    this.#trackDegrees = trackDegrees;
    this.#map?.triggerRepaint();
  }

  /**
   * Compiles the shaders.
   *
   * Throws an error with the log of WebGL when the shaders do not compile or link.
   */
  onAdd(map: MapLibreMap, gl: WebGL2RenderingContext) {
    this.#map = map;
    // After the loss of the WebGL context, the previous texture is not valid.
    this.#texture = null;
    let program = (this.#program = gl.createProgram());
    let shaders = [
      [gl.VERTEX_SHADER, VERTEX_SHADER],
      [gl.FRAGMENT_SHADER, FRAGMENT_SHADER],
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
      throw new Error(`Ownship shaders do not link: ${gl.getProgramInfoLog(program)}`);
    }
  }

  render(gl: WebGL2RenderingContext, { defaultProjectionData }: CustomRenderMethodInput) {
    let map = this.#map;
    // The icon is missing while the map loads its sprite again.
    let icon = map?.getImage(ICON);
    if (!map || !icon || !this.position) return;

    // This uses the 64-bit numbers of JavaScript, because 32-bit shader numbers are not precise
    // enough for world coordinates. The symbol would tremble at high zoom levels.
    let matrix = defaultProjectionData.mainMatrix;
    function project(x: number, y: number) {
      return [0, 1, 2, 3].map((row) => matrix[row] * x + matrix[row + 4] * y + matrix[row + 12]);
    }

    let mapCenter = MercatorCoordinate.fromLngLat(map.getCenter());
    let { x, y } = MercatorCoordinate.fromLngLat(positionCoordinates(this.position));
    // Draws the symbol in the copy of the world that is closest to the map center.
    x += Math.round(mapCenter.x - x);

    // On a tilted map, MapLibre shrinks distant symbols only half as much as the map.
    let centerDistance = project(mapCenter.x, mapCenter.y)[3];
    let size = ICON_SIZE * (0.5 + (0.5 * project(x, y)[3]) / centerDistance);
    let worldSize = 512 * 2 ** map.getZoom();
    let halfWidth = (size * icon.data.width) / icon.pixelRatio / 2 / worldSize;
    let track = (this.#trackDegrees * Math.PI) / 180;
    let cos = halfWidth * Math.cos(track);
    let sin = halfWidth * Math.sin(track);
    let corners = [
      project(x - cos + sin, y - sin - cos),
      project(x + cos + sin, y + sin - cos),
      project(x - cos - sin, y - sin + cos),
      project(x + cos - sin, y + sin + cos),
    ];
    let pitch = (map.getPitch() * Math.PI) / 180;
    let blur = 0.105 / map.getPixelRatio() / (Math.cos(pitch) * centerDistance);

    let program = this.#program!;
    gl.useProgram(program);
    gl.activeTexture(gl.TEXTURE0);
    this.#texture ??= createIconTexture(gl, icon.data);
    gl.bindTexture(gl.TEXTURE_2D, this.#texture);
    gl.uniform4fv(gl.getUniformLocation(program, 'u_corners'), corners.flat());
    gl.uniform1f(gl.getUniformLocation(program, 'u_size'), size);
    gl.uniform1f(gl.getUniformLocation(program, 'u_blur'), blur);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  onRemove(_map: MapLibreMap, gl: WebGL2RenderingContext) {
    gl.deleteProgram(this.#program);
    gl.deleteTexture(this.#texture);
    this.#map = this.#program = this.#texture = null;
  }
}
