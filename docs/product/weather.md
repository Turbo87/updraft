# Weather

Status: Current behavior

The weather view shows the newest satellite image of the region on the flight map, and the images of
the 2 hours before it. It helps the pilot to see the clouds outside the visible range and how they
develop.

## Weather view

The Weather row of the Main Menu opens the view at `/weather`. The row is disabled during a
[replay](replay.md), because the image does not match the time and the place of the replay.

The view uses the map of the [Flight View](flight-view.md) at zoom level 6, the smallest level of the
[basemap](basemap.md). It follows the ownship until the pilot drags the map. The close button and the
system Back return to the screen that opened the Main Menu, as for a
[control sheet](flight-view.md#control-sheets). The map then has its previous position, zoom, and
follow mode.

The satellite image covers the terrain and the roads. Borders, place names, and the ownship stay
above it. The view hides all other flight data on the map, the target bar, the pinned targets, and
the infoboxes. A tap on the map has no effect.

The map shows tiles of only one time. Areas without a loaded tile show the basemap.

## Past images

A slider at the bottom of the map selects the image. It has one position for every 10 minutes, from
2 hours before the newest shown image on the left to this image on the right. Images older than 3
hours have no position, because the shell deletes them. Without a past image, there is no slider.

The slider has a position also for an image that is missing or incomplete, so that all steps have
the same length. The view always shows the selected time, and never an image of another time.

Loaded tiles appear while the pilot moves the slider. When the pilot releases it, the shell loads the
missing tiles of the selected image for the visible map. This does not depend on the setting for
background loading.

At the right end, the view changes to newer images as they arrive. A selected past image stays, and
its position moves to the left. After it has left the range, the view shows the oldest image of the
slider. The selection ends when the view closes.

## Time and status

The view shows the time of the image in UTC, not its age. A time of another UTC day includes the
date. The time has the caution colour when the image is 60 minutes old or older. An old image stays
on the map.

Without an image, one of these texts replaces the time:

- **Loading:** The first tile is not complete.
- **Offline:** There is no network, or the server is not reachable.
- **No image:** The server does not deliver the image.

**Offline** also appears beside the time of an image. For a selected past image, these texts can also
appear beside the time:

- **Loading:** Tiles of the visible map are missing, and the shell loads them.
- **No image:** The server does not deliver any of the visible tiles.

The satellite measures visible light, so the image is black at night.

## Satellite images

The shell loads the layer `mtg_fd:vis06_hrfi` directly from the EUMETView service of EUMETSAT. The
satellite makes one image of Europe and Africa every 10 minutes. EUMETView normally publishes it
about 16 minutes after its time.

### Background loading

The shell also loads images while the weather view is closed, so that recent images are available
with bad reception. Loading continues while the screen is off, and during a replay for the real
position. It starts with the first position after the start of the app, also on the ground.

The setting [Load satellite images in the background](settings.md#map-settings) turns this off. The
shell then loads images only while the weather view is open, and past images only when the pilot
selects them.

When all tiles of the newest image are loaded, the shell loads the tiles around the ownship of the
12 images before it, the newest image first. These are the images of the slider. This also fills the gaps after a time without
a network.

In Central Europe in summer, background loading needs about 2 to 4 MB per hour in daylight, and up
to 7 MB for the past images after the start of the app. It also loads the black images at night,
which need less than 0.5 MB per hour.

### Tiles

Each image consists of Web Mercator tiles at zoom level 7 with 512 × 512 pixels. One tile is about
200 km wide in Central Europe. The shell first loads the tiles of the visible map for a selected past
image, because the pilot waits for them. It then loads these tiles of the newest image, in this order:

1. The tiles that cover about 300 km in each direction around the ownship, from the ownship outward
2. While the view is open, the tiles of the visible map, from its center outward. The maximum is 64
   tiles.

The tiles have a fixed grid, and the order starts at the tile of the ownship. The requests therefore
do not show the exact position of the ownship.

Without a selection, the view changes to a newer image when the tiles of this image fill the visible
map. Until then, the shell also loads missing tiles of the shown image, after the tiles of the newer
one. Without a shown image, the view shows each tile as soon as it is complete.

### Stored images

The shell stores all loaded tiles on the device, also the tiles outside the area around the ownship.
The view therefore shows them without a network and after a restart.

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

The images are in `satellite.sqlite` in the app data directory. At startup, the shell logs a warning
and deletes this database if it is damaged, has invalid values, or has a newer version than Updraft
supports. If the shell cannot open or write the database, it logs a warning and keeps new images
only in memory until Updraft stops. The view shows no message.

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
