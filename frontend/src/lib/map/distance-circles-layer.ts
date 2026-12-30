import type {
  CustomLayerInterface,
  CustomRenderMethodInput,
  Map as MapLibreMap,
} from 'maplibre-gl';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { LabelSpace, ScreenPoint } from './distance-circles';

import { MercatorCoordinate } from 'maplibre-gl';

import { getLocale } from '#lib/paraglide/runtime.js';
import { COLOR_SLATE_500, COLOR_WHITE } from './colors.generated';
import { createProgram, glslColor } from './custom-layer';
import { circleOffsets, labelPosition, RING_POINTS, visibleDistances } from './distance-circles';
import { positionCoordinates } from './ownship';

/**
 * The largest change of the latitude for which a circle keeps its offsets. The size of a circle in
 * the Mercator projection depends on the latitude, but this change moves no visible point by more
 * than about 0.01 CSS pixels.
 */
const MAX_LATITUDE_CHANGE = 0.0005;

/** The number of points in the vertex buffer for each circle. */
const BUFFER_POINTS = RING_POINTS + 3;

/** The size of one vertex in the buffer: two 32-bit numbers. */
const VERTEX_BYTES = 8;

/** The font of the other bold map labels, in the CSS format. */
const LABEL_FONT = '700 12px "Barlow Semi Condensed"';

/** The height of a label image with its halo, in CSS pixels. */
const LABEL_HEIGHT = 24;

/** The width of the white halo around the text of a label, in CSS pixels. */
const HALO_WIDTH = 2;

/**
 * Draws the line of a circle as a triangle strip with two vertices at each point.
 *
 * The positions are `x`, `y`, and `w` in clip space. `u_x` and `u_y` are the changes of the position
 * for one unit of `MercatorCoordinate`.
 */
const LINE_VERTEX_SHADER = `#version 300 es
layout(location = 0) in vec2 a_previous;
layout(location = 1) in vec2 a_offset;
layout(location = 2) in vec2 a_next;
uniform vec3 u_center;
uniform vec3 u_x;
uniform vec3 u_y;
uniform vec2 u_viewport;
uniform float u_half_width;
out vec2 v_side;

void main() {
  vec3 position = u_center + u_x * a_offset.x + u_y * a_offset.y;
  vec2 along = a_next - a_previous;
  vec3 change = u_x * along.x + u_y * along.y;
  // This form has no division by w, so it is also correct for points behind the camera.
  vec2 direction = normalize((change.xy * position.z - position.xy * change.z) * u_viewport);
  vec2 normal = vec2(-direction.y, direction.x);
  float side = float(gl_VertexID & 1) * 2.0 - 1.0;
  position.xy += normal * side * u_half_width * 2.0 / u_viewport * position.z;
  gl_Position = vec4(position.xy, 0.0, position.z);
  v_side = vec2(side * u_half_width * position.z, position.z);
}`;

/** Draws a line of 1 CSS pixel above a halo of 3 CSS pixels, both with smooth edges. */
const LINE_FRAGMENT_SHADER = `#version 300 es
precision highp float;
uniform float u_pixel_ratio;
uniform float u_line_opacity;
uniform float u_halo_opacity;
in vec2 v_side;
out vec4 color;

void main() {
  float middle_distance = abs(v_side.x / v_side.y);
  float line = u_line_opacity * clamp(0.5 * u_pixel_ratio + 0.5 - middle_distance, 0.0, 1.0);
  float halo = u_halo_opacity * clamp(1.5 * u_pixel_ratio + 0.5 - middle_distance, 0.0, 1.0);
  color = ${glslColor(COLOR_SLATE_500)} * line + ${glslColor(COLOR_WHITE)} * halo * (1.0 - line);
}`;

/** Draws an image. `u_area` has the lower left and the upper right corner in clip space. */
const LABEL_VERTEX_SHADER = `#version 300 es
uniform vec4 u_area;
out vec2 v_image_position;

void main() {
  vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  v_image_position = vec2(corner.x, 1.0 - corner.y);
  gl_Position = vec4(mix(u_area.xy, u_area.zw, corner), 0.0, 1.0);
}`;

const LABEL_FRAGMENT_SHADER = `#version 300 es
precision highp float;
uniform sampler2D u_image;
in vec2 v_image_position;
out vec4 color;

void main() {
  color = texture(u_image, v_image_position);
}`;

export type DistanceCircles = {
  /** The position of the ownship symbol, which is the center of the circles. */
  position: LatLon;
  unit: DistanceUnit;
  /** Draws the lines with more contrast, so that they are visible above the weather images. */
  prominent: boolean;
};

/** A visible circle with the points of `circleOffsets()`. */
type Ring = { distance: number; offsets: Float32Array };

/** The values `x`, `y`, and `w` in clip space. The layers draw without a depth. */
type ClipVector = [number, number, number];

/** Converts an offset from the center of the circles to clip space. */
type Projection = {
  center: ClipVector;
  /** The change for one unit of `MercatorCoordinate` to the east. */
  x: ClipVector;
  /** The change for one unit of `MercatorCoordinate` to the south. */
  y: ClipVector;
};

/** The circles that the line layer and the label layer draw. */
export class DistanceCircleRings {
  /** The circles to draw, or `null` for none. A change needs a repaint of the map. */
  circles: DistanceCircles | null = null;
  #cached: { key: string; latitudeDegrees: number; rings: Ring[] } | null = null;

  /**
   * Returns the circles that are visible with the current camera.
   *
   * The result is the same array until a circle changes its shape or another circle is visible.
   */
  visible(map: MapLibreMap): Ring[] {
    if (!this.circles) return [];
    let { position, unit } = this.circles;
    let { latitudeDegrees } = position;
    let { clientWidth, clientHeight } = map.getCanvas();
    let corners = [0, clientWidth].flatMap((x) =>
      [0, clientHeight].map((y) => map.unproject([x, y]).toArray()),
    );
    let distances = visibleDistances(position, unit, map.getZoom(), corners);
    // The first point of each circle is at the top of the screen.
    let bearing = map.getBearing();

    let key = [unit, bearing, ...distances].join();
    let cached = this.#cached;
    if (
      cached?.key !== key ||
      Math.abs(cached.latitudeDegrees - latitudeDegrees) > MAX_LATITUDE_CHANGE
    ) {
      let rings = distances.map((distance) => {
        return { distance, offsets: circleOffsets(latitudeDegrees, distance, unit, bearing) };
      });
      cached = this.#cached = { key, latitudeDegrees, rings };
    }
    return cached.rings;
  }

  /**
   * Returns the projection for a matrix from units of `MercatorCoordinate` to clip space.
   *
   * This calculates the center with the 64-bit numbers of JavaScript, because 32-bit shader numbers
   * are not precise enough for world coordinates. The offsets are small enough for them.
   */
  projection(map: MapLibreMap, matrix: ArrayLike<number>): Projection {
    let { x, y } = MercatorCoordinate.fromLngLat(positionCoordinates(this.circles!.position));
    // Draws the circles in the copy of the world that is closest to the map center.
    x += Math.round(MercatorCoordinate.fromLngLat(map.getCenter()).x - x);
    let column = (index: number): ClipVector => [
      matrix[4 * index],
      matrix[4 * index + 1],
      matrix[4 * index + 3],
    ];
    let [xAxis, yAxis, origin] = [column(0), column(1), column(3)];
    let along = (row: number) => xAxis[row] * x + yAxis[row] * y + origin[row];
    return { center: [along(0), along(1), along(2)], x: xAxis, y: yAxis };
  }
}

/**
 * Draws the lines of the distance circles in the same frame as the ownship symbol and the camera.
 *
 * A line layer and a symbol layer with GeoJSON sources need no shaders. But MapLibre passes new data
 * of such a source through a worker, while the ownship symbol and the camera move on the main thread.
 * The circles then follow the symbol one or more frames later. In follow mode, they jump away from the
 * symbol and back, by up to the whole movement of the ownship between two positions. This is most
 * visible on the labels, in a fast replay, and on a slow phone.
 *
 * More frequent updates of the sources do not solve this, because each update still arrives too late.
 * The comment of `OwnshipLayer` lists more alternatives and their disadvantages.
 *
 * A custom layer calculates the places of the circles while it draws them, from the camera of the
 * same frame. It also saves work, because no circle goes through the worker while the ownship moves.
 *
 * The disadvantages are the shaders, the text images of `DistanceCircleLabelsLayer`, and that
 * `queryRenderedFeatures()` does not find the circles. Replace both layers with a line layer and a
 * symbol layer when MapLibre can move the data of a source without the worker.
 *
 * Add this layer with `mountCustomLayer()`, because MapLibre does not restore it after the loss of the
 * WebGL context.
 */
export class DistanceCircleLinesLayer implements CustomLayerInterface {
  readonly id = 'distance-circles-line';
  readonly type = 'custom';

  /** The distances of the circles in the last frame, in the selected unit. */
  drawn: number[] = [];
  #rings: DistanceCircleRings;
  #map: MapLibreMap | null = null;
  #program: WebGLProgram | null = null;
  #vertexArray: WebGLVertexArrayObject | null = null;
  #buffer: WebGLBuffer | null = null;
  /** The circles in the vertex buffer. */
  #uploaded: Ring[] | null = null;

  constructor(rings: DistanceCircleRings) {
    this.#rings = rings;
  }

  /** Compiles the shaders. Throws the errors of `createProgram()`. */
  onAdd(map: MapLibreMap, gl: WebGL2RenderingContext) {
    this.#map = map;
    this.#program = createProgram(gl, LINE_VERTEX_SHADER, LINE_FRAGMENT_SHADER);
    this.#vertexArray = gl.createVertexArray();
    this.#buffer = gl.createBuffer();
    // After the loss of the WebGL context, the new buffer is empty.
    this.#uploaded = null;
  }

  render(gl: WebGL2RenderingContext, { defaultProjectionData }: CustomRenderMethodInput) {
    let map = this.#map!;
    let rings = this.#rings.visible(map);
    this.drawn = rings.map(({ distance }) => distance);
    if (rings.length === 0) return;

    let program = this.#program!;
    let uniform = (name: string) => gl.getUniformLocation(program, name);
    let { center, x, y } = this.#rings.projection(map, defaultProjectionData.mainMatrix);
    let { width, height } = map.getCanvas();
    let pixelRatio = map.getPixelRatio();
    let { prominent } = this.#rings.circles!;
    gl.useProgram(program);
    gl.uniform3fv(uniform('u_center'), center);
    gl.uniform3fv(uniform('u_x'), x);
    gl.uniform3fv(uniform('u_y'), y);
    gl.uniform2f(uniform('u_viewport'), width, height);
    gl.uniform1f(uniform('u_pixel_ratio'), pixelRatio);
    // The halo is 3 CSS pixels wide, and its smooth edge needs half a device pixel on each side.
    gl.uniform1f(uniform('u_half_width'), 1.5 * pixelRatio + 0.5);
    gl.uniform1f(uniform('u_line_opacity'), prominent ? 0.8 : 0.45);
    gl.uniform1f(uniform('u_halo_opacity'), prominent ? 0.6 : 0.35);

    gl.bindVertexArray(this.#vertexArray);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#buffer);
    if (this.#uploaded !== rings) {
      gl.bufferData(gl.ARRAY_BUFFER, lineVertices(rings), gl.DYNAMIC_DRAW);
      this.#uploaded = rings;
    }
    // One strip for each circle is much faster than one small instance for each part of the line.
    for (let index of rings.keys()) {
      for (let attribute = 0; attribute < 3; attribute++) {
        let start = (index * BUFFER_POINTS + attribute) * 2 * VERTEX_BYTES;
        gl.enableVertexAttribArray(attribute);
        gl.vertexAttribPointer(attribute, 2, gl.FLOAT, false, VERTEX_BYTES, start);
      }
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 2 * (RING_POINTS + 1));
    }
    gl.bindVertexArray(null);
  }

  onRemove(_map: MapLibreMap, gl: WebGL2RenderingContext) {
    gl.deleteProgram(this.#program);
    gl.deleteVertexArray(this.#vertexArray);
    gl.deleteBuffer(this.#buffer);
    this.#map = this.#program = this.#vertexArray = this.#buffer = this.#uploaded = null;
  }
}

/**
 * Returns two equal vertices for each point of the circles.
 *
 * The points of each circle start with the point before the first one and end with the point after the
 * last one. The shader needs both neighbors of a point for the direction of the line.
 */
function lineVertices(rings: Ring[]): Float32Array<ArrayBuffer> {
  let vertices = new Float32Array(rings.length * BUFFER_POINTS * 4);
  let next = 0;
  for (let { offsets } of rings) {
    for (let index = -1; index < BUFFER_POINTS - 1; index++) {
      let point = (index + RING_POINTS) % RING_POINTS;
      let [x, y] = [offsets[2 * point], offsets[2 * point + 1]];
      vertices.set([x, y, x, y], next);
      next += 4;
    }
  }
  return vertices;
}

/** A label with its halo. The size is in CSS pixels. */
type LabelImage = { texture: WebGLTexture; width: number };

/**
 * Draws the labels of the distance circles. `DistanceCircleLinesLayer` explains why this is a custom
 * layer.
 *
 * A custom layer cannot use the text of MapLibre. This layer draws each text one time with a 2D canvas
 * and the web font of the app, and then moves the image. The labels do not take part in the collision
 * detection of MapLibre, so they never hide another label.
 *
 * The lines are a separate layer, because the airspaces are between the lines and the labels.
 */
export class DistanceCircleLabelsLayer implements CustomLayerInterface {
  readonly id = 'distance-circle-labels';
  readonly type = 'custom';

  /** The text and the center of each label in the last frame. */
  drawn: ({ text: string } & ScreenPoint)[] = [];
  #rings: DistanceCircleRings;
  #labelSpace: (map: MapLibreMap) => LabelSpace;
  #map: MapLibreMap | null = null;
  #program: WebGLProgram | null = null;
  #images = new Map<string, LabelImage>();
  /** The device pixels for each CSS pixel in the images. */
  #imagePixelRatio = 0;
  #fontReady = false;

  /** `labelSpace` runs in each frame with circles. */
  constructor(rings: DistanceCircleRings, labelSpace: (map: MapLibreMap) => LabelSpace) {
    this.#rings = rings;
    this.#labelSpace = labelSpace;
  }

  /**
   * Compiles the shaders and loads the font. The labels appear after the font is loaded, or with a
   * font of the system when that fails.
   *
   * Throws the errors of `createProgram()`.
   */
  onAdd(map: MapLibreMap, gl: WebGL2RenderingContext) {
    this.#map = map;
    this.#program = createProgram(gl, LABEL_VERTEX_SHADER, LABEL_FRAGMENT_SHADER);
    // After the loss of the WebGL context, the previous textures are not valid.
    this.#images.clear();
    void this.#loadFont();
  }

  async #loadFont() {
    try {
      await document.fonts.load(LABEL_FONT);
    } catch (error) {
      console.warn(`Font for the distance circles did not load: ${error}`);
    }
    this.#fontReady = true;
    this.#map?.triggerRepaint();
  }

  render(gl: WebGL2RenderingContext, { defaultProjectionData }: CustomRenderMethodInput) {
    this.drawn = [];
    let map = this.#map!;
    let rings = this.#fontReady ? this.#rings.visible(map) : [];
    if (rings.length === 0) return;

    let { clientWidth, clientHeight } = map.getCanvas();
    let { mainMatrix } = defaultProjectionData;
    let { center, x, y } = this.#rings.projection(map, mainMatrix);
    let mapCenter = MercatorCoordinate.fromLngLat(map.getCenter());
    let centerW = mainMatrix[3] * mapCenter.x + mainMatrix[7] * mapCenter.y + mainMatrix[15];
    let toScreen = (offsetX: number, offsetY: number): ScreenPoint | null => {
      let clip = (row: number) => center[row] + x[row] * offsetX + y[row] * offsetY;
      let w = clip(2);
      if (w <= 0) return null;
      return {
        x: ((1 + clip(0) / w) / 2) * clientWidth,
        y: ((1 - clip(1) / w) / 2) * clientHeight,
        // On a tilted map, MapLibre shrinks distant labels only half as much as the map.
        scale: 0.5 + (0.5 * centerW) / w,
      };
    };

    let program = this.#program!;
    gl.useProgram(program);
    gl.activeTexture(gl.TEXTURE0);
    this.#removeImagesOfOtherPixelRatio(gl, map.getPixelRatio());
    let space = this.#labelSpace(map);
    let { unit } = this.#rings.circles!;
    for (let { distance, offsets } of rings) {
      let pointAt = (index: number) => toScreen(offsets[2 * index], offsets[2 * index + 1]);
      let label = labelPosition(pointAt, space);
      if (!label) continue;
      let text = `${distance.toLocaleString(getLocale())} ${unit}`;
      this.drawn.push({ text, ...label });

      let image = this.#bindImage(gl, text);
      let halfWidth = (label.scale * image.width) / clientWidth;
      let halfHeight = (label.scale * LABEL_HEIGHT) / clientHeight;
      let clipX = (2 * label.x) / clientWidth - 1;
      let clipY = 1 - (2 * label.y) / clientHeight;
      gl.uniform4f(
        gl.getUniformLocation(program, 'u_area'),
        clipX - halfWidth,
        clipY - halfHeight,
        clipX + halfWidth,
        clipY + halfHeight,
      );
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
  }

  onRemove(_map: MapLibreMap, gl: WebGL2RenderingContext) {
    gl.deleteProgram(this.#program);
    for (let { texture } of this.#images.values()) gl.deleteTexture(texture);
    this.#images.clear();
    this.#map = this.#program = null;
  }

  #removeImagesOfOtherPixelRatio(gl: WebGL2RenderingContext, pixelRatio: number) {
    if (pixelRatio === this.#imagePixelRatio) return;
    for (let { texture } of this.#images.values()) gl.deleteTexture(texture);
    this.#images.clear();
    this.#imagePixelRatio = pixelRatio;
  }

  /** Binds the texture of a label to the active texture unit, and creates it for a new text. */
  #bindImage(gl: WebGL2RenderingContext, text: string): LabelImage {
    let image = this.#images.get(text);
    if (image) {
      gl.bindTexture(gl.TEXTURE_2D, image.texture);
    } else {
      image = createLabelImage(gl, text, this.#imagePixelRatio);
      this.#images.set(text, image);
    }
    return image;
  }
}

/** Draws a text with its halo into a new texture, and leaves the texture bound. */
function createLabelImage(
  gl: WebGL2RenderingContext,
  text: string,
  pixelRatio: number,
): LabelImage {
  let canvas = document.createElement('canvas');
  let context = canvas.getContext('2d')!;
  context.font = LABEL_FONT;
  // One more pixel on each side keeps the smooth edge of the halo inside of the image.
  let textWidth = context.measureText(text).width + 2 * (HALO_WIDTH + 1);
  canvas.width = Math.ceil(textWidth * pixelRatio);
  canvas.height = Math.ceil(LABEL_HEIGHT * pixelRatio);
  let width = canvas.width / pixelRatio;

  // A new size resets the state of the context.
  context.scale(pixelRatio, pixelRatio);
  context.font = LABEL_FONT;
  context.textAlign = 'center';
  context.lineJoin = 'round';
  context.lineWidth = 2 * HALO_WIDTH;
  context.strokeStyle = COLOR_WHITE;
  context.fillStyle = COLOR_SLATE_500;
  // This puts the text at the same height as MapLibre does.
  let baseline = LABEL_HEIGHT / 2 + 3.6;
  context.strokeText(text, width / 2, baseline);
  context.fillText(text, width / 2, baseline);

  let texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return { texture, width };
}
