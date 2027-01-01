# Waypoints

Status: Current behavior

Updraft imports local SeeYou CUP and CUPX waypoint files through Settings. Each file
remains an independent source. The core owns immutable parsed datasets. The
Tauri shell owns the file picker, persistent storage, and GeoJSON delivery.

## Import and storage

An import replaces the source with the exact same display filename and enables
it. Other sources remain unchanged. Identical waypoints in different files remain
separate. Restarting the application reloads enabled source files.

The importer uses `seeyou-cup` to parse the full CUP file, including its task
section. Updraft retains only the waypoint data and shows the parser warnings
in Settings. Import stores the original bytes before parsing them. A parser
error or a file with no valid waypoints leaves the stored source unavailable.
An invalid replacement replaces the previous file and removes its waypoints
from rendering and arrival calculations. A failed source-file write preserves
the previous bytes. Removing a file requires confirmation and removes only
that source.

A CUPX file contains a CUP file and the images of its waypoints. The importer
uses `seeyou-cupx` for a file name with the extension `.cupx`, in upper or lower
case. All rules for CUP files on this page also apply to the CUP data in a CUPX
file. `a.cup` and `a.cupx` are two different sources. Updraft stores the complete
CUPX file, and the details show [the images](#images). At startup and when the
pilot enables the source, it reads only the names of the images. A file without
images gives no warning. If Updraft finds the image archive but cannot open it,
it imports the waypoints and shows a warning. Damage at the end of the image
archive can also make the complete file invalid, or give no warning.

Storage uses atomic file replacement. If catalog publication fails after a
disk change, the command reports an error and retains the disk change.
Restart reloads the stored files.

The importer retains the name, coordinates, CUP type, MSL elevation, runway
direction and dimensions, frequency text, description, and the names of the
images in a CUPX file. It does not import tasks or navigation targets.

Some CUP files contain the runway direction 0 and no runway length, or a length
of zero, when the runway is unknown. The importer ignores this direction, so the
map symbol and the details show no runway direction. It keeps the direction 0 of
a runway with a length, and it always keeps the direction 360.

A stored source that cannot be read or parsed appears as unavailable. Other
sources remain usable.

## Unknown elevations

Some waypoints in CUP files have no elevation, or one that is not valid. Updraft then uses the
[offline terrain](terrain.md) elevation at this position, at any height. Without terrain data, the
elevation stays unknown. The waypoint then has no arrival height, and its symbol is violet if it is
landable.

Some CUP files contain an elevation of 0 m when the elevation is not known. The arrival height
would then be too high, and an unreachable airfield could be green. Updraft uses the terrain
elevation when the file contains exactly 0 m and the offline terrain is more than 20 m high at this
position.

Both rules apply to all waypoint types, and to all places that show or use the elevation.

Real airfields near the sea also have an elevation of 0 m. The terrain data there is seldom more
than 20 m too high. When it is, the arrival height is too low, which is the safe direction. If the
terrain is at most 20 m high, the 0 m stays, and the arrival height is at most about 20 m too high.

Without terrain data at the position, an elevation of 0 m stays, because Updraft cannot check it. The
arrival height can then be too high by the full elevation of the airfield. The same applies after a
terrain read failure.

The elevations follow each change of the terrain files, also in a [replay](replay.md). A change
that affects a waypoint advances the catalog generation, as an activation change does. An open
details page then shows that the waypoint is no longer available, and the pilot must open it again.
The
navigation target, pinned targets, and task points store the elevation from the file, if it has one, and their
arrival heights use the current terrain.

## Source activation

An empty `.disabled` marker beside a stored waypoint file records its disabled state.
Files without a marker are enabled. Disabled sources remain listed in Settings.
The shell does not read or parse them, including at startup. The core retains
no waypoints, warnings, or load errors for them. They do not participate in map
rendering, selection, details, or arrival calculations.

The `set_waypoints_enabled()` command persists the choice before publishing
the new catalog. Enabling parses the file again and restores its warnings or
load error. A load error leaves the source enabled and unavailable. A failed
persistence operation does not publish a catalog change. Import and removal
clear the disabled marker. The Data page in Settings provides activation controls.

An activation change advances the catalog generation. Map features and arrival
results from the previous generation become invalid. Source indices include
disabled sources so waypoint and arrival feature IDs agree.

## Map and details

Grass, solid, and gliding airfields share a plain circle symbol. Other CUP
types have distinct symbols. All symbols appear from zoom 6 and grow smoothly
between zoom 6 and 8. Below zoom 6, the map shows no waypoints and no arrival
heights, because they would cover most of the map. The [task](tasks.md) and the
[navigation target](navigation.md) stay visible. Icon halos scale with the
symbols. Labels appear from zoom 8, reserve 8 pixels of collision padding, and
give priority to landables. Arrival labels allow overlap and use a fixed
position below the symbol. Other labels can move above or below the symbol. A
landable with a runway direction shows an oriented runway.

A map tap opens the map inspection. Waypoint results include waypoints within a
24-pixel hit radius, which is smaller [below zoom
6](map-inspector.md#sources-of-the-results). The search runs once for each
selected position and again after the waypoint data changes. A later pan or zoom
keeps the results.
Landable waypoints come first. In each group, the waypoint closest to the selected position comes first. Each row shows elevation, frequency, and notes, in that order, and links to details.
The waypoint kind appears when notes are empty.
The distance from the ownship is on the right side of the row. A distance of 10
or more in the selected unit has no decimal.
A landable row shows the arrival height above the distance. The inspection
has its own arrival subscription for the landables in the result, so the
values stay current when the user pans the map. The value has the color of
its arrival status. A stale value is grey. The symbol of the landable has the
same color, and it is violet without an arrival.
Details omit runway length and width when they are absent or zero.
When the terrain [replaces an unknown elevation](#unknown-elevations), the details show the
terrain elevation and a note. The note gives the 0 m from the file, or says that the file has no
elevation. The row and the map have no mark. When the elevation is not known, the details show a
dash, and the row leaves the elevation out.
Details use the selected altitude unit for elevation. Runway dimensions remain
in metres. Frequency and notes appear as source text.

### Images

The details show all images of a waypoint from a CUPX file below the notes, in the order of the file.
Each image has the full width of the page, but it is not enlarged or cropped. It is at most as high as
the area between the header and the buttons, so the pilot can see all of it without scrolling. There is
no full-screen view.

Updraft shows JPEG and PNG images. It detects the format from the content, because some files contain
PNG images with the name of a JPEG image. It ignores references to images that are not in the file. A
short message takes the place of an image that cannot be shown, and the other details stay usable.

The details request each image with the longer side of the screen in pixels as the largest size. The
shell scales a larger image down to this size, and it prepares only one image at a time. This keeps
the memory use low on every device. The largest known image has 36 megapixels. An image that is not
larger than the requested size keeps its original bytes. There is no limit for the size of an image in
the file.

### Waypoint IDs

Waypoint IDs include the catalog generation. A source change invalidates old
detail links. IDs do not persist across application restarts.

## Arrival margins

Updraft calculates direct-glide arrivals for grass airfields, solid airfields,
gliding airfields, and outlanding sites from every active waypoint source.
The second label line shows the signed arrival margin after subtracting field
elevation and the configured arrival reserve. For example, an arrival 450 m
above the field with a 200 m reserve displays `+250m`. Labels use the selected
altitude unit and round only to whole units.

Symbol and runway-outline colours use the unrounded result:

- Green means arrival at or above the reserve.
- Amber means arrival above field elevation but below the reserve.
- Red means arrival below the reserve and at or below field elevation.

The calculation uses fused MSL altitude, the active polar with current bugs
and water, and the selected MacCready value. GNSS altitude alone can supply
the fused altitude. The last known wind remains usable after it becomes stale
or its estimator resets. When no wind estimate exists, the calculation assumes
zero wind.

The solver accounts for headwind, tailwind, and crosswind. It selects a true
airspeed between the density-corrected minimum-sink speed and 400 km/h.
It minimises `(sink + MC) / ground speed` along the track to the waypoint.
Height loss uses physical polar sink only. Air density remains constant for
each glide, using the ISA density at the current fused altitude. There is no
separate MC-0 or safety-MC result.

Stale position or altitude retains the last input and encloses the margin in
parentheses, such as `(+250m)`. Symbol colours remain active. Stale wind alone
does not add parentheses. Missing position, altitude, polar, or field elevation, or wind that
prevents forward progress at any allowed speed, gives a violet symbol and a
name-only label. Negative margins remain valid results.

Arrival labels allow overlap and use a fixed anchor so changing values do not
restart label fading or wait for collision placement. Their offset includes
the spacing that variable-anchor placement adds from collision padding.
Nearby arrival labels can overlap. Basemap label fading remains enabled.

From zoom 5.5, the map requests all landables in the viewport plus a 10% buffer
on each side. It shows them from zoom 6, so they are usually ready when the
pilot zooms in. Below zoom 5.5, Updraft calculates no arrivals for the map.
The viewport of a request changes only when an edge of the map has moved by at
least 5% of the map width or height. Follow mode moves the map in each frame,
and the buffer covers these small movements.

Viewport changes and glide performance changes request an immediate calculation,
limited to one start per 100 ms. MacCready, bugs, water, load, and the polar
change the glide performance. Sensor changes and other changes, such as the
arrival reserve, request a calculation once one second has passed since the last
start. Pending changes use the latest inputs. Only one calculation runs at a
time. Previous results remain visible until a replacement arrives. Landables
outside the previous buffer wait for the next batch. Catalog changes discard
results from the previous catalog.

These values describe a straight glide through uniform wind and still vertical
air. They do not check terrain, obstacles, airspace, or landing-site suitability.
Native desktop delivery has been confirmed. Final layout acceptance, Android
validation, and performance measurements remain open.
