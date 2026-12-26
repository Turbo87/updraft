/**
 * Builds `world.mbtiles` from the levels 4 and 5 of an OpenFreeMap planet file.
 *
 * Run `pnpm build:world-map` from the repository root. See `README.md` for the content of the map.
 */

import { rmSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

import { VectorTile } from '@mapbox/vector-tile';
import { fromVectorTileJs } from '@maplibre/vt-pbf';
import { PbfReader } from 'pbf';
import { PMTiles } from 'pmtiles';

const PLANET_URL = 'https://btrfs.openfreemap.com/areas/planet/20261220_080001_pt/tiles.pmtiles';
const OUTPUT = fileURLToPath(new URL('world.mbtiles', import.meta.url));
const ZOOM_LEVELS = [4, 5];
/** The number of tiles that load at the same time. The row count of each level is a multiple of it. */
const PARALLEL_REQUESTS = 4;

/** The layers of the map, with the features and the properties that the build keeps. */
const LAYERS = {
  water: { keep: () => true, properties: [] },
  // OpenFreeMap marks ordinary borders as disputed, such as the Dutch land border at level 5.
  // Without `disputed` and `claimed_by`, the map style draws all borders as solid lines.
  boundary: {
    keep: ({ properties }) => properties.admin_level === 2 && properties.maritime !== 1,
    properties: ['admin_level'],
  },
  transportation: {
    keep: ({ properties }) => ['motorway', 'trunk'].includes(properties.class),
    properties: ['class'],
  },
  place: {
    keep: (feature) =>
      ['country', 'city'].includes(feature.properties.class) && isInsideTile(feature),
    properties: ['class', 'name_en', 'rank', 'capital'],
  },
};

/**
 * Tells whether the point is inside its tile.
 *
 * The tiles also contain the places of all adjacent tiles. MapLibre does not draw these copies.
 */
function isInsideTile(feature) {
  let [[{ x, y }]] = feature.loadGeometry();
  return x >= 0 && x < feature.extent && y >= 0 && y < feature.extent;
}

function pick(properties, names) {
  return Object.fromEntries(Object.entries(properties).filter(([name]) => names.includes(name)));
}

/** Returns the reduced layer, or `undefined` if no feature is left. */
function reduceLayer(layer, { keep, properties: names }) {
  let features = Array.from({ length: layer.length }, (_, index) => layer.feature(index))
    .filter(keep)
    .map((feature) => ({
      type: feature.type,
      extent: feature.extent,
      properties: pick(feature.properties, names),
      loadGeometry: () => feature.loadGeometry(),
    }));
  if (features.length === 0) return undefined;
  let { version, name, extent } = layer;
  return { version, name, extent, length: features.length, feature: (index) => features[index] };
}

/** Returns the reduced tile as gzip data, or `undefined` if no layer is left. */
function reduceTile(data) {
  let source = new VectorTile(new PbfReader(new Uint8Array(data)));
  let layers = {};
  for (let [name, rules] of Object.entries(LAYERS)) {
    let layer = source.layers[name] && reduceLayer(source.layers[name], rules);
    if (layer) layers[name] = layer;
  }
  if (Object.keys(layers).length === 0) return undefined;
  return gzipSync(fromVectorTileJs({ layers }), { level: 9 });
}

let planet = new PMTiles(PLANET_URL);
let database = new DatabaseSync(':memory:');
database.exec(`
  CREATE TABLE metadata (name TEXT, value TEXT);
  CREATE TABLE tiles (zoom_level INTEGER, tile_column INTEGER, tile_row INTEGER, tile_data BLOB);
  CREATE UNIQUE INDEX tile_index ON tiles (zoom_level, tile_column, tile_row);
`);
let insertMetadata = database.prepare('INSERT INTO metadata VALUES (?, ?)');
let { attribution } = await planet.getMetadata();
insertMetadata.run('name', 'World map');
insertMetadata.run('format', 'pbf');
insertMetadata.run('attribution', attribution);
insertMetadata.run('license', 'https://opendatacommons.org/licenses/odbl/1-0/');
let insertTile = database.prepare('INSERT INTO tiles VALUES (?, ?, ?, ?)');

for (let z of ZOOM_LEVELS) {
  let size = 2 ** z;
  for (let x = 0; x < size; x++) {
    console.log(`Level ${z}: column ${x + 1} of ${size}`);
    for (let start = 0; start < size; start += PARALLEL_REQUESTS) {
      let rows = Array.from({ length: PARALLEL_REQUESTS }, (_, index) => start + index);
      let tiles = await Promise.all(rows.map((y) => planet.getZxy(z, x, y)));
      for (let [index, y] of rows.entries()) {
        let data = tiles[index] && reduceTile(tiles[index].data);
        // MBTiles counts the rows from the south.
        if (data) insertTile.run(z, x, size - 1 - y, data);
      }
    }
  }
}

// The old file stays if a request fails.
rmSync(OUTPUT, { force: true });
database.prepare('VACUUM INTO ?').run(OUTPUT);
