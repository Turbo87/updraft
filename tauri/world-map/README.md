# World map

`world.mbtiles` contains the vector tiles of the zoom levels 4 and 5 for the complete world. The
shell embeds it, because the Enroute files start at level 6. The
[basemap document](../../docs/product/basemap.md) describes its use.

The tiles have the OpenMapTiles schema, but the build keeps only these parts:

| Layer            | Features                    | Properties                           |
| ---------------- | --------------------------- | ------------------------------------ |
| `water`          | all                         |                                      |
| `boundary`       | land borders of countries   | `admin_level`                        |
| `transportation` | motorways and trunk roads   | `class`                              |
| `place`          | countries and cities        | `class`, `name_en`, `rank`, `capital` |

All borders are ordinary borders, because the file does not contain the marks for disputed borders.

## Source

The tiles come from the OpenFreeMap planet file `20261220_080001_pt`. `build.js` reads only the two
levels from this file, which is a download of about 55 MB:

```sh
pnpm build:world-map
```

The same planet file gives the same map. The bytes of the file can differ between operating systems
and Node.js versions.

OpenFreeMap can delete old planet files. For newer data, select a `tiles.pmtiles` file of
`areas/planet` from the [file list](https://btrfs.openfreemap.com/files.txt). Change `PLANET_URL` in
`build.js`, and the name in this document and in `THIRD_PARTY_LICENSES.md`. Do not read the tiles
from `tiles.openfreemap.org`, because the [terms of service](https://openfreemap.org/tos/) do not
allow automated downloads from there.

[THIRD_PARTY_LICENSES.md](../../THIRD_PARTY_LICENSES.md#world-map) contains the licenses.
