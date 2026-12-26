# Airspace

Status: Current behavior

Updraft imports local OpenAir files as independent sources. Each source has
one canonical polygon dataset. The core owns the catalog and publishes its
status. The Tauri shell owns file selection, storage, and GeoJSON delivery.
Enabled, valid sources are active together. Duplicate airspaces remain separate.

## Import

The platform file picker supplies source bytes and a display name. The
shell stores the original bytes, then the `updraft_airspace` crate parses all
OpenAir records. A file must have a display filename. An import adds that filename
or replaces only the source with the exact same filename. Import enables the source.
Other sources remain unchanged. Settings lists each source and requires
confirmation before removal.
An invalid import remains stored and appears as unavailable with a parsing or
geometry error. An invalid replacement replaces the previous file and removes
its airspaces from the active dataset.

The importer converts supported points, circles, arcs, and polygon segments to
polygon exterior rings. Curves use a maximum one-metre chord error. Unsupported
or invalid geometry makes the stored source unavailable. The importer does not
publish a partial dataset.

Each imported airspace receives an `AirspaceId` from its zero-based position in
the parsed dataset. The ID is stable only for that dataset. It is not durable
across source replacement.

## Canonical model

The canonical `Airspace` stores:

- dataset-local ID and optional name
- ICAO class, airspace type, and optional activity
- lower and upper limits with optional minimum and maximum limits
- activation flags, dates, operating hours, and remarks
- source country values
- frequencies and transponder settings
- one polygon exterior ring

Altitude limits distinguish ground, MSL altitude, AGL height, flight level, and
unlimited. Physical values use typed units.

OpenAir v2 class and type values map to the OpenAIP numeric model where
possible. The importer converts recognized legacy class values to an
unclassified airspace with the matching type. It also converts the nonstandard
legacy `AC GSEC` form to a gliding sector. A conflicting class and type or an
unsupported class makes the complete source unavailable. An unsupported or absent
type becomes `Other`. OpenAir currently supplies no country value, activity,
activation dates, or operating hours.

Country values are unvalidated source text. A later OpenAIP importer must keep
one scalar or ordered array without applying a country registry.

## Core state

The airspace topic contains a catalog generation and source statuses in
filename order. An empty source list means that no source is configured.
Each source is either:

- `disabled`, with its filename.
- `active`, with its filename and airspace count.
- `unavailable`, with its filename and a safe load-error category.

The core stores the catalog and datasets behind immutable shared references.
Each catalog replacement advances the process-local generation. The query
returns the catalog and its generation from one snapshot. It does not clone or
serialize geometry on the driver thread.

## Storage

The Tauri shell stores the original bytes of each source in the application
data directory under `airspaces/`. Encoded filenames retain exact source names,
including case differences. Long encoded names use subdirectories. The original
bytes remain authoritative. Updraft parses enabled files again at startup.

An empty `.disabled` marker beside a source records the disabled state. Files
without a marker are enabled. Disabled files remain listed. The shell does not
read or parse them, including at startup. The core retains no geometry or load
error for them. They do not appear in map rendering, selection, or details.

The `set_airspace_enabled()` command persists the choice before publishing the
new catalog. Enabling reads and parses the file again. A load error leaves the
source enabled and unavailable. A failed persistence operation does not publish
a catalog change. Import and removal clear the disabled marker. The Data page
in Settings provides activation controls.

Import and removal prepare a catalog replacement from the current snapshot.
Import stores the selected bytes before parsing them. A failed write keeps
the previous source. If catalog publication fails after a disk change,
the command reports an error and retains the disk change. Restart reloads the
stored files. Other sources remain unchanged.

A stored file that cannot be read or parsed appears as `unavailable`. Other
sources remain usable. An unreadable source subdirectory is logged and skipped.
Its filenames cannot be recovered until the directory becomes readable.
The frontend receives safe error categories instead of technical error text.

The earlier `airspace.txt` and `airspace.json` layout is not loaded or migrated.
Users must import the airspace file again. Updraft leaves those old files untouched.

## GeoJSON resource

The Tauri shell serves the current snapshot from
`updraft://localhost/airspace.geojson`. The response uses
`application/geo+json`, disables caching, and returns an empty FeatureCollection
when no dataset is active.

Each feature uses `generation:source-index:record-id` as its GeoJSON ID.
The source index follows catalog filename order. The properties include the
same `id` and the `sourceName`. MapLibre promotes the `id` property so polygon
queries retain the string ID. IDs do not persist across application restarts.
The geometry is the canonical polygon. Properties use OpenAIP-compatible names and
numeric codes. Optional values are absent instead of null. An unlimited limit
uses the Updraft extension `{ "unlimited": true }`.

The projection includes all canonical metadata needed by airspace details. It
does not include OpenAIP service, audit, or ownership fields.

## Map and details

MapLibre renders two layers: one inner-band layer and one boundary layer. Each
airspace receives at most one inner band.
Airspace type selects the boundary color, dash pattern, and band color.
Control zones, gliding sectors, radio mandatory zones,
airport traffic zones, and traffic information zones and areas receive bands.
Classes A through D and restricted and protected areas also receive bands.
The bands grow linearly from zero width at zoom 6 to full width at zoom 8.
Gliding-sector bands use ten pixels and 25% opacity. Other bands use seven pixels
and 20% opacity.
Below zoom 6, the boundaries become thinner and paler, because the airspaces of
a whole country would otherwise hide the map. At zoom 4, they have 40% of their
width and 40% opacity.
FIS sectors use green dotted boundaries. Military training areas use slate
dotted boundaries and translucent inner bands.
Airspace interiors remain transparent, except for the selected airspace.

While the details of an airspace are open, the map highlights this airspace. It
has a solid four-pixel outline on a white halo and a fill with 18% opacity. The
outline has the boundary color of the airspace type. The fill has the band
color, or the boundary color if the airspace has no band. The highlight does not
show the dash pattern of the type. The boundaries and bands of all airspaces dim
to 30% of their opacity below the highlight. The highlight is below the trail, the
traffic, and the ownship. It ends when the details close or when the detail link
becomes invalid.

When the details open, the camera shows the whole airspace in the map area that
the sheet does not cover. A margin of 32 pixels stays around the airspace. The
camera fits the airspace again when the sheet changes between peek and half or
when the device rotates. At full height in portrait, the camera does not move.
The fit keeps the bearing of the map. It does not zoom in closer than zoom 12,
so that the surroundings of a small airspace stay visible. An airspace that is
too large for the [minimum zoom](flight-view.md#map-session) does not fit. The
camera then shows the tapped position in the middle. Without a tapped position,
it shows the center of the airspace.

When the details end, the camera moves back to its earlier center and zoom. In
follow mode, the map uses the ownship as the center. After a map tap, the new
position is the center, and the camera jumps to it. The details end when the user goes back, closes the
sheet, taps the map, or opens another screen, and when the detail link becomes
invalid.

When the user drags, zooms, rotates, or tilts the map while the details are
open, the camera neither fits the airspace again nor returns. This also applies to a
move before the airspace loads. The next details that open fit their airspace again.

The catalog generation changes the resource URL after an import, removal, or
activation change.

A normal map tap finds the airspaces that contain the tapped position. The map
inspection finds them again when the catalog changes. `/airspaces/[id]` displays
one feature from the current rendered dataset in the
[map inspector](map-inspector.md). Every import, removal, or activation
change invalidates old detail links, including links to unchanged sources. A direct or stale ID produces an explicit not-found state
when it does not identify a current feature.

Each airspace row in the map inspection shows the name, the class, the type,
and the primary frequency. A badge shows the class as a letter. An unclassified
airspace has no badge. The upper and the lower limit are on the right. An icon
shows the outline of the airspace shape in its map color and marks the selected
position. The rows are sorted by lower limit. An AGL limit counts from the terrain elevation at the selected position.
Without terrain at the position, an AGL limit counts as if the ground were at 0
m MSL. The rows show after the terrain elevation is known, so that no row moves
later. Rows with equal lower limits are sorted by upper limit.

The header of the details shows the name on one line, then the class badge and
the type. While the details are scrolled, the header shows only the name.

A row of boxes shows the position of the ownship relative to the airspace, an
altitude bar, and the upper and the lower limit. The limits show in the display unit.

The horizontal distance is the distance from the GPS position to the closest
point on the boundary of the airspace. Inside the airspace, the box shows
"Inside". The backend measures the distance again after each change of the GPS
position. The distance shows "–" without a GPS position or a measurement. It
uses the stale-value color while the GPS position is stale.

The vertical distance is the height of the ownship above the upper limit or below
the lower limit. Between the limits, the box shows "Inside".

The vertical distance compares each limit with a value of the ownship:

- An MSL limit uses the derived MSL altitude.
- An AGL limit uses the AGL height, which counts from the terrain below the
  ownship. The ground as the lower limit needs no terrain.
- A flight level uses the pressure altitude. Without a fresh pressure altitude,
  the app converts the flight level with the QNH and uses the derived MSL
  altitude. If both altitudes are stale, it uses the pressure altitude.

The vertical distance shows "–" if it depends on an unknown value. It uses the
stale-value color if it depends on a stale value.

The altitude bar shows the airspace in its map colors and the ownship altitude
as a line. It shows the ground if it is less than 600 m below the lower limit.
The line uses the stale-value color if the bar depends on a stale value. The bar
shows "–" if it cannot place a limit. It needs the terrain elevation below the
ownship to place the ground as a limit.

A box below the row shows the primary frequency and the primary
squawk. The header of the frequency is the station name, or "Frequency" if there
is no name or no frequency. A missing value shows "–". The box lists at most two
other frequencies in small type, and then the number of the remaining ones.

The action bar has buttons to ignore the warnings of the airspace for 5 minutes,
today, or always. They are disabled, because the app has no airspace warnings
yet.

The reference section shows the data of the airspace as the source publishes
it. It starts with the full name, because the header can cut off a long name.
It shows a field only if the source has it. Activation flags that are false and
an activity value that means no activity do not show. It also leaves out the
country and the primary flags of frequencies and transponder codes.

The operating hours show one line for all days with the same times and the same
notes. The notes are the NOTAM flag, the exclusion of public holidays, and the
remarks of a period. They show below each line that they apply to. The remarks
of all operating hours show at the end. If the airspace and all its periods are
by NOTAM, only the activation shows it.

A limit shows in the unit of the source, then in the display unit if it
differs. A flight level also shows its approximate altitude above mean sea
level and the QNH that it uses. An AGL limit shows no altitude above mean sea
level.

## Excluded behavior

The current contract does not include per-file enable/disable controls, an OpenAIP
importer, vertical or class filters, durable IDs, downloads, labels, airspace
warnings, or editing.
