# Weather

Status: Current behavior

The weather view shows the newest satellite image and the rain of the region on the flight map, and
the images of the 2 hours before them. It helps the pilot to see the clouds and the rain outside the
visible range and how they develop.

## Weather view

The Weather row of the Main Menu opens the view at `/weather`. The row is disabled during a
[replay](replay.md), because the images do not match the time and the place of the replay.

The view uses the map of the [Flight View](flight-view.md). It opens at zoom level 6. The pilot can
zoom out to level 4, where a phone in portrait shows about 1200 km from west to east. The map has no
tilt while the view is open, because a tilted map would need many more tiles. The view follows the
ownship until the pilot drags the map.

The close button and the system Back return to the screen that opened the Main Menu, as for a
[control sheet](flight-view.md#control-sheets). The map then has its previous position, zoom, tilt,
and follow mode.

The satellite image covers the terrain and the roads, and the rain covers the satellite image.
Borders, place names, the [distance circles](#distance-circles), and the ownship stay above both. The
view hides all other flight data on the map, the target bar, the pinned targets, and the infoboxes. A
tap on the map has no effect.

Each layer shows tiles of only one time. Areas without a loaded tile show the map below the layer.

### Layers

Two buttons turn the satellite images and the rain on and off. Both are on after the start of the app,
and the selection stays until Updraft stops. While a layer is off, the shell loads its images only in
the [background](#background-loading).

### Distance circles

The [distance circles](flight-view.md#distance-circles) show how far away a shower is, because a tap on
the map does not show the distance. They have the same distances and the same setting as in the Flight
View. The lines have more contrast, so that they are visible above clouds and rain.

The lines are above the rain, and below the borders and the place names. The labels are above the place
names, and below the ownship. A label also moves along its circle when the time, the buttons at
the top, or the slider would cover it.

## Past images

A slider at the bottom of the map selects the time for all visible layers. The right end shows the
newest image of each layer. The other positions are the full 10 minutes of the 2 hours before the
newest image of all layers. Images older than 3 hours have no position, because the shell deletes
them. Without a past image, there is no slider.

Rain arrives earlier than the satellite image of the same time. If a layer does not have an image of
the selected time yet, it keeps its newest image.

The slider has a position also for an image that is missing or incomplete, so that all steps have
the same length. Only the step to the right end can be shorter, because rain has an image every 5
minutes.

Loaded tiles appear while the pilot moves the slider. When the pilot releases it, the shell loads the
missing tiles of the selected images for the visible map. This does not depend on the setting for
background loading.

At the right end, the view changes to newer images as they arrive. A selected past time stays, and
its position moves to the left. After it has left the range, the view shows the oldest position of the
slider. The selection ends when the view closes.

## Time and status

The view shows the time of the images in UTC, not their age. A time of another UTC day includes the
date. Old images stay on the map. When the visible layers show images of different times, each time
has the name of its layer.

Without an image, one of these texts replaces the time:

- **Loading:** The first tile is not complete.
- **Offline:** There is no network, or the server is not reachable.
- **No image:** The server does not deliver the image.

**Offline** also appears beside the time of an image. For a selected past image, these texts can also
appear beside the time:

- **Loading:** Tiles of the visible map are missing, and the shell loads them.
- **No image:** The server does not deliver the visible tiles, and the map shows no tile of the image.

**No radar coverage** appears when the visible map is outside the area of the rain radar composite.

A text that does not apply to all visible layers has the name of its layer.

The satellite image has natural colours by day. At night, it shows the clouds in infrared light and the
lights of cities.

## Background loading

The shell also loads images while the weather view is closed, so that recent images are available
with bad reception. Loading continues while the screen is off, and during a replay for the real
position. It starts with the first position after the start of the app, also on the ground.

The setting [Load weather images in the background](settings.md#map-settings) turns this off. The
shell then loads images only while the weather view is open, and past images only when the pilot
selects them.

When all tiles of the newest image of a layer are loaded, the shell loads the tiles around the ownship
of the 12 images before it at full 10 minutes, the newest image first. These are the images of the
slider. This also fills the gaps after a time without a network.

In Central Europe, the satellite images need about 1.5 to 2.5 MB per hour, also at night, and up to
5 MB for the past images after the start of the app. The rain needs about 2 to 4 MB per hour, and up
to 7 MB for the past images. These values for rain are from December.

## Satellite images

The shell loads the layer `mtg_fd:rgb_geocolour` directly from the EUMETView service of EUMETSAT. The
satellite makes one image of Europe and Africa every 10 minutes. EUMETView normally publishes it
about 20 minutes after its time.

### Tiles

Each image consists of Web Mercator tiles with 512 × 512 pixels. The tiles around the ownship have the
zoom level 7. One of them is about 200 km wide in Central Europe. The tiles of the visible map get
coarser when the pilot zooms out, so that they need less data and fill the map sooner:

| Zoom of the map | Zoom level of the tiles |
| --- | --- |
| Below 5 | 5 |
| From 5 | 6 |
| From 6 | 7 |

The map contains only the loaded tiles that are at least partly visible, to limit the memory. It shows
the tiles of all levels, with the most detailed tile on top.

The shell first loads the tiles of the visible map for a selected past image, because the pilot waits
for them. It then loads these tiles of the newest image, in this order:

1. The tiles that cover about 300 km in each direction around the ownship, from the ownship outward
2. While the view is open, the tiles of the visible map, from its center outward. The maximum is 64
   tiles.

The tiles have a fixed grid, and the order starts at the tile of the ownship. The requests therefore
do not show the exact position of the ownship.

Without a selection, the view changes to a newer image when the tiles of this image fill the visible
map. Until then, the shell also loads missing tiles of the shown image, after the tiles of the newer
one. Without a shown image, the view shows each tile as soon as it is complete.

### Stored images

These rules apply to each layer. The shell stores all loaded tiles on the device, also the tiles
outside the area around the ownship. The view therefore shows them without a network and after a
restart.

An image is complete when all tiles around the ownship are loaded. It stays complete when the
ownship moves to other tiles. Without a position, an image cannot become complete.

After a restart, the view starts with the newest complete image. Without a complete image, it starts
with the newest incomplete one. While the view is closed, a newer complete image replaces the image
that the view showed last.

The shell deletes an image with all its tiles when it is older than 3 hours. It always keeps these
images:

- The newest complete image
- The shown image
- The newest image of the server

The satellite images are in `satellite.sqlite` and the rain is in `rain.sqlite` in the app data
directory. At startup, the shell logs a warning and deletes a database if it is damaged, has invalid
values, or has a newer version than Updraft supports. If the shell cannot open or write a database,
it logs a warning and keeps new images of the layer only in memory until Updraft stops. The view
shows no message.

### Requests

The shell reads the time of the newest image from the capabilities of the layer every 5 minutes. Each
tile request contains the time, because EUMETView can otherwise send an image that is months old.

At most four requests run at the same time, because EUMETView limits the request rate. A request has
a 20-second timeout and a 1 MiB limit for the decompressed response.

The requests pause while the [network state](../architecture.md#network-state) is unavailable, and
resume immediately when the network returns. After a failed connection, they pause for 10 seconds.
After an HTTP error or an answer that is not an image, the shell repeats the request after one
minute. The same applies to a timeout for a tile of an image before the newest one, because
EUMETView can need more than a minute for such a tile. If the server does not deliver the newest
image and the view shows no image, the shell loads the image before it. If the server does not
deliver a tile of a past image, the shell loads the other past images first.

The shell logs the first failure as a warning. An HTTP error or a timeout for an image before the
newest one is not a warning, because EUMETView does not have the images of all times. The About page
credits EUMETSAT.

## Rain

The shell loads the composite of the maximum reflectivity (`DBZH`) directly from the open data of
EUMETNET OPERA. It contains the weather radars of most European countries with cells of 1 km, and has
an image every 5 minutes. OPERA normally publishes it about 5 minutes after its time, but sometimes
only after 15 minutes. The order of the requests, the rules for the shown image, and the
[storage](#stored-images) are the same as for satellite images.

The composite contains no radars in Italy and Austria. Radars of the neighbouring countries cover a
part of them. The maximum reflectivity can show rain that does not reach the ground.

### Colours

| Reflectivity | Colour |
| --- | --- |
| Below 10 dBZ | Transparent |
| From 10 dBZ | Light blue |
| From 20 dBZ | Blue |
| From 30 dBZ | Dark blue |
| From 40 dBZ | Yellow |
| From 45 dBZ | Orange |
| From 50 dBZ | Red |
| From 55 dBZ | Purple |

Echoes below 10 dBZ are often not rain. Grey diagonal lines mark areas of the composite without radar
coverage. Areas without lines and without a colour have no rain.

### Blocks

The files are GeoTIFF files with blocks of 512 × 512 cells. The shell loads the first 8 KiB of a file,
which contain the positions of the blocks, and then only the necessary blocks. These are the tiles of
the rain layer. The shell stores only the colours of their cells.

For the map, the shell renders Web Mercator tiles from the loaded blocks. In Central Europe, a pixel
of these tiles is about 390 m wide, and about 780 m below map zoom 5. Both are smaller than a cell, so
the rain keeps its detail of 1 km at each zoom. While blocks are missing, the tiles have gaps.

The shell loads the blocks that cover 300 km in each direction around the ownship, usually four of
them, and the blocks of the visible map while the view is open. The blocks have a fixed grid, and the
order starts at the block of the ownship. The requests therefore do not show the exact position of the
ownship.

### Requests

The server has no index of the newest image. The shell requests the possible files of the past hour,
the newest one first, until the server has one. While the view is open, it does this every minute for
the images at full 5 minutes. While the view is closed, it does this every 5 minutes, and only for the
images at full 10 minutes. The rain therefore needs about twice as much data while the view is open.

The shell uses the EUMETSAT server of the open radar data. If this server fails or does not have a
file, it uses the backup at ECMWF. The rules for parallel requests, pauses, and repetitions are the
same as for satellite images. The About page credits EUMETNET and names the CC BY 4.0 license.
