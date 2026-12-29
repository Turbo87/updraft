# Aircraft

Status: Current behavior

An aircraft refers to an [aircraft preset](../../CONTEXT.md) or has no preset. It
has one or more configurations, for example 15 m and 18 m. One configuration of
one aircraft is active. A new installation has an LS 8 with 15 m as the example
aircraft.

An aircraft stores the permanent IDs of its preset and of the preset
configurations. Of the other values, it stores only those that differ from the
preset. A corrected preset value therefore reaches each stored aircraft that
does not have an own value. Only an empty mass from the pilot is always an own
value, also if it is the same as the typical mass of the preset.

An aircraft without a preset stores all its values. Its first configuration has no
name. The polar, the wing area, the water tanks, the speeds, the flap settings, the
handicaps, the masses, the seats, the arms, the limits of the center of gravity, and the
engine are empty until the pilot enters them. It has no equipment and no trim ballast at
first.

The name of a configuration can replace the name from the preset. All
configurations of an aircraft have different names. Uppercase and lowercase
letters make no difference here.

## Identity

Updraft stores these values with each aircraft:

- The registration. Only the example aircraft has none.
- The optional competition ID. It keeps the case that the pilot enters.
- A list of [radio IDs](../../CONTEXT.md), without the kind of each address.
- The optional name of the type. It replaces the name from the preset.

The radio IDs of the active aircraft [hide the own aircraft](traffic.md#own-aircraft) from
the traffic.

## Aircraft list

The Main Menu and the [flight setup](flight-setup.md) open the aircraft list at
`/aircraft`. In both, the link shows the registration of the active aircraft, its type,
and its active configuration. With one configuration, it shows no configuration name.
The list is sorted by registration. Each aircraft shows its tail fin, registration, and
type, and its configurations as buttons. One tap selects the aircraft and the
configuration together. With one configuration, the list shows no configuration name.
Instead, one button selects the aircraft. On the active aircraft, this button stays and
shows "Active", so that the list does not move after a selection. If the pilot opened
the list from the flight setup, a selection returns there, because the pilot can then
see the new takeoff mass.

The edit button opens the page of the aircraft at `/aircraft/<id>`. It links to
the [identity page](#identity-page), the [seats and the baggage](#seats), the [engine](#engine), the
[equipment and the trim ballast](#equipment-and-ballast), and one page for each group of
values:

- The [polar and the wing area](#polar-and-wing-area). The link shows the best glide
  ratio with its speed and the wing area, for example "44 @ 102 km/h, 10.5 m²".
- The [water ballast](#water-ballast). The link shows the tanks, for example "2 tanks,
  195.5 L".
- The [speeds](#speeds). The link shows VNE and the stall speed.
- The [flaps](#flaps). The link shows the number of settings.
- The [masses](#masses). The link shows the empty mass and the maximum takeoff mass.
- The [center of gravity](#center-of-gravity). The link shows the limits.
- The [handicaps](#handicaps). The link shows the known values, for example "DMSt 108,
  OLC 108".

With several configurations, the page lists them instead of the links to these groups.
The list shows the same values as the link to the polar. The [page of each
configuration](#configuration-page) then has these links.

A button below them [adds a configuration](#adding-a-configuration). The pilot can
remove the aircraft there after a confirmation. The core rejects the removal of the
active aircraft, so one aircraft always remains.

A button below the list [adds an aircraft](#adding-an-aircraft).

The example aircraft shows the registration D-1234 and the word "example"
behind its type. Updraft does not store this registration.

## Identity page

The page at `/aircraft/<id>/identity` changes the registration, the name of the
type, the competition ID, and the radio IDs.

Updraft saves a text when the pilot leaves the field, presses Enter, or leaves
the page. It saves an added or removed radio ID immediately. If a change fails,
the text stays in the field, and Updraft tries again when the pilot leaves the
field again.

- **Registration:** Updraft stores it in capital letters. It does not save an
  empty registration. The example aircraft becomes a normal aircraft with its
  first registration. The registration of another aircraft in the list causes a
  hint, but is permitted.
- **Type:** an empty field restores the name from the preset. A button beside
  the field does the same. It shows only while the names differ. The name does
  not change the preset. Without a preset, the page offers the types that the
  aircraft database has for the registration.
- **Radio IDs:** the pilot enters six hexadecimal digits. The page asks for the
  IDs of installed devices only, because the ID of a portable device does not
  belong to the aircraft. The page marks an ID that a connected FLARM device transmits.
  If the aircraft does not have this ID, one tap adds it.

The fields for the registration and the type accept at most 100 characters, because
an [IGC file](igc-log.md) contains no more. The field for the competition ID accepts
at most 10. The pages that [add an aircraft](#adding-an-aircraft) have the same limits.

Updraft searches the [aircraft database](../../CONTEXT.md) for the stored
registration. The page offers the competition IDs and the radio IDs that it
finds and that the aircraft does not have. One tap adds a value. The type in the
aircraft database shows only beside a radio ID when the aircraft has a preset,
because the aircraft keeps the values of its preset. An icon marks each value
from the aircraft database.

## Seats

The page at `/aircraft/<id>/seats` selects the seats of the aircraft. All configurations
share them:

- Single-seater
- Two-seater, with one seat behind the other
- Two-seater with seats side by side

Updraft saves a selection immediately. The page marks the seats of the preset, and their
selection restores the value of the preset.

The page also has the optional [arm](../../CONTEXT.md) of each seat and of the baggage. They
are only for the [center of gravity](flight-setup.md#center-of-gravity). Two seats side by
side have one arm together. Updraft saves each arm when the pilot leaves the field. An empty
field or the button beside it restores the arm of the preset. A preset has arms only for its
own seats, so they are not known after the selection of other seats.

An aircraft without a preset has no seats at first. The page then selects nothing. Until the
pilot selects the seats, the aircraft has one seat.

## Engine

The page at `/aircraft/<id>/engine` selects the engine of the aircraft. All configurations
share it. The page has two rows of buttons:

- **Engine:** the use of the engine. A sustainer can extend a flight, but it cannot launch
  the aircraft. An engine for self-launch can. An aircraft can also have no engine.
- **Drive:** petrol, electric, or jet. This row shows only with an engine.

Updraft saves a selection immediately. A new engine starts with the drive of the preset.
Without a drive from the preset, Updraft saves the engine only after the pilot selects the
drive. When the engine differs from the preset, the page names the engine of the preset, and
a button restores it.

An aircraft without a preset has no known engine at first, and some presets do not say
whether the aircraft has one. The page then selects nothing.

With a petrol or jet engine, the page also has three optional values for the fuel. They use
the [display units](settings.md#display-units):

- **Fuel capacity:** all fuel tanks together, without the unusable fuel. It is the limit for
  the fuel in the [flight setup](flight-setup.md#fuel).
- **Consumption:** the volume that the engine uses in one hour. No calculation uses it yet.
- **Arm:** the distance behind the reference datum of the flight manual, with the same
  button for the sign as for the [equipment](#equipment-and-ballast). It is only for the
  [center of gravity](flight-setup.md#center-of-gravity).

Updraft saves each value when the pilot leaves the field, like a text on the identity page.
The capacity and the consumption must be above zero. An empty field or the button beside it
restores the value of the preset. The fuel values stay after a change of the engine, so they
come back with the next petrol or jet engine.

An electric engine has no fuel. Batteries that the empty mass does not include are
[equipment](#equipment-and-ballast). A change of the engine does not change the equipment.

## Equipment and ballast

The page at `/aircraft/<id>/equipment` lists the [removable
equipment](../../CONTEXT.md) and the [trim ballast](../../CONTEXT.md) of the aircraft. All
configurations share them. The empty mass does not include them. Masses and arms use the
[display units](settings.md#display-units).

A tap on an item opens a sheet with its values. **Save** stores them together. A button in
the sheet removes the item without a confirmation. A button below each list adds an item.

- **Equipment:** a name and a mass.
- **Trim ballast:** a name, a maximum mass, and the mass of one piece. An aircraft can have
  several trim ballasts, for example in the nose and in the fin. The default mass of one
  piece is 1 kg. One piece cannot be heavier than the maximum mass.
- **Arm:** the optional distance behind the reference datum of the flight manual. It is
  negative in front of the datum. A button changes the sign, because the number keyboard of
  some phones has no minus key. The arm is only for the
  [center of gravity](flight-setup.md#center-of-gravity).

Each item of a list has a different name, because the name identifies the item. Uppercase
and lowercase letters make no difference.

An aircraft stores the complete list of the equipment or of the trim ballast when one item
differs from the preset. A corrected preset value then no longer reaches this list. A
button above each list restores the preset. It shows only while the lists differ and only
if the preset has such items. Many presets do not have all equipment of the real aircraft.

### Items on board

The pilot selects the items on board in the [flight
setup](flight-setup.md#equipment-and-ballast). Updraft stores the selection with each
aircraft. A restart, a new flight, and a change of the aircraft or the configuration do not
change it.

- At first, only the propulsion equipment of the preset is on board, for example the
  batteries of an electric engine. The aircraft usually flies with it. All other items of a
  preset can be options.
- An item that the pilot adds is on board.
- A changed item keeps its state, on board or not. This is also true for a new name.
- Trim ballast starts without pieces. A changed trim ballast keeps the pieces that fit.

## Configuration page

With several configurations, each one has a page at
`/aircraft/<id>/configurations/<id>`. It links to the pages for the polar and the wing
area, the water ballast, the speeds, the flaps, the masses, the center of gravity, and the
handicaps, as the
[page of the aircraft](#aircraft-list) does with one configuration. With one
configuration, its name does not matter, so no page links here.

The pilot changes the name here. Updraft saves it when the pilot leaves the field,
like a text on the identity page. It does not save a name that another
configuration of the aircraft has. An empty field or the button beside it restores
the name from the preset. Without a name from the preset, Updraft does not save an
empty field.

The pilot can remove the configuration here after a confirmation. The core rejects
the removal of the active configuration, so the polar in use does not change. It
also rejects the removal of the last configuration of an aircraft.

A configuration without a name shows as "Standard" beside other configurations.
Updraft does not store this name.

## Polar and wing area

The page at `/aircraft/<id>/configurations/<id>/polar` changes the polar and the
wing area of one configuration. Speeds, sink, the mass, and the area use the
[display units](settings.md#display-units).

The polar has three points of speed and sink, and the reference mass at which
they are valid. The fields accept a positive or a negative sink, and a decimal
point or a decimal comma. The points can have any order.

**Save** stores the four parts together. Updraft uses the old polar until then,
because a polar with only a part of the new numbers can look correct and give
wrong arrival heights. The curve follows the fields. It also shows the best
glide and the minimum sink at the reference mass.

- **Discard changes** goes back to the saved polar. It shows only while the
  fields differ from the saved polar. The Back button then asks before it
  discards the changes.
- **Use preset** fills in the polar of the preset, and the pilot saves it like
  other values. It shows only while the saved polar differs from the preset and
  nothing is unsaved.

Only one of these buttons shows at a time. A dashed line shows the polar that
this button goes back to, and a legend names both lines.

The glide calculation cannot use each polar. The page then says so and shows the
points and their curve in red. The pilot cannot save such a polar:

- Two points have the same speed, or the reference mass is not above zero.
- The curve has no positive minimum of the sink at a positive speed.
- The sink decreases up to the fastest point.

Updraft saves the wing area when the pilot leaves the field, like a text on the
identity page. An empty field or the button beside it restores the value of the
preset.

Without a preset, no button restores a value. Empty fields remove the polar or
the wing area. For an [unknown preset](#persistence), the page also says that
this version does not know it. The pilot can enter own values. They stay when a
later version knows the preset again.

## Water ballast

The page at `/aircraft/<id>/configurations/<id>/water-ballast` lists the water tanks
of one configuration with their total capacity. Volumes use the [display
units](settings.md#display-units). The [performance
sheet](flight-view.md#performance-sheet) changes the water in the tanks of the active
configuration.

A tap on a tank opens a sheet with its values. **Save** stores them together.
**Remove tank** removes the tank without a confirmation. **Add tank** opens an empty
sheet, and the new tank goes to the end of the list.

- **Name:** each tank of a configuration has a different name, because the name
  identifies the same tank in all configurations. Uppercase and lowercase letters
  make no difference.
- **Capacity:** it must be above zero.
- **Can dump in flight:** for example, the pilot can empty some trim tanks only on
  the ground.
- **Time from full to empty:** minutes and seconds, only for a tank that can dump in
  flight. The field adds the colon, because the number keyboard of many phones has
  none. The last two digits are the seconds, so `430` becomes `4:30`. The time is
  optional, because many flight manuals do not give it. The list then shows "Dump
  time unknown", and a [dump](flight-view.md#performance-sheet) does not reduce the
  water in this tank.
- **Arm:** optional, as for the [equipment](#equipment-and-ballast).

A configuration stores the complete list when one tank differs from the preset. A
corrected preset value then no longer reaches its tanks. A button beside the total
capacity restores all tanks of the preset. It shows only while the lists differ.

The page distinguishes an aircraft without tanks from an aircraft with unknown
tanks:

- **No tanks:** the preset says so, or the pilot removed all tanks of the preset.
- **Not set:** the preset does not say whether the aircraft has tanks, or the aircraft
  has no known preset. The page says that Updraft does not know it. After the pilot
  removes the last own tank, the tanks are not set again.

For an [unknown preset](#persistence), the page also says that this version does not
know it, like the page for the polar.

### Water in the tanks

Updraft stores the water of the active configuration only, by the name of each tank. A
change of the aircraft, the configuration, or its tanks reduces the water to fit,
without a question:

- A tank with the same name keeps its water, up to the new capacity.
- The water in all other tanks is lost. It does not come back after a change back to
  the old configuration.

## Speeds

The page at `/aircraft/<id>/configurations/<id>/speeds` shows the limits and the other
speeds of one configuration. Speeds, altitudes, and the mass use the [display
units](settings.md#display-units). The task panel hides an impossible [task speed](tasks.md#task-speed)
with VNE at low altitude. No other part of Updraft uses these speeds yet.

A scale shows the markings of the airspeed indicator. Each marking shows one value of
the page:

- The green arc goes from the stall speed to VRA. A real airspeed indicator starts it
  at a higher speed, because it uses the maximum mass and neutral flaps.
- The yellow arc goes from VRA to VNE.
- The red line is VNE, and the yellow triangle is the approach speed.

Each row shows the same marking before the name of its speed. VA has no marking. The
symbols have a subscript, as in a flight manual.

A tap on a speed opens a sheet. **Save** stores the values of the sheet together. An
empty speed uses the value of the preset. Without a value from the preset, the page
shows "Not set". Without a VA, the page shows VRA as VA.

Each speed replaces only the same speed of the preset. The values that the pilot
entered have more contrast than the other values. When a speed differs from the preset, **Use preset** in its sheet fills in the value of the preset, and the
pilot saves it like another value. Two groups of values change only together:

- **Stall speed:** the speed and the optional mass at which it is valid.
- **VNE:** the speed, the altitude, and the table, because the table of the preset does
  not fit another VNE.

### VNE by altitude

VNE is constant up to an altitude that the pilot can change. An empty altitude means
2000 m. Above this altitude, the page shows VNE for several altitudes from one of two
sources:

- **Calculated:** the true airspeed stays constant. The core calculates the speeds with
  the density of the ISA. The altitudes have steps of 1000 m or 5000 ft.
- **Own table:** the pilot enters pairs of altitude and speed. The table starts with the
  calculated values. Updraft sorts it by altitude and ignores empty rows. An empty
  table is the same as the calculated values.

A preset has a table when the calculation does not repeat the table of the flight
manual.

### Contradictions

The pilot cannot save a speed or a mass that is not above zero, an altitude below zero,
the same altitude twice, or an altitude in the table that is not above the altitude of
the constant VNE. The pilot also cannot save a new mass without the stall speed, or a
new altitude without VNE.

The page only warns when speeds contradict each other, because the pilot changes them
one at a time:

- A speed is higher than VNE.
- The approach speed is not higher than the stall speed.
- The table has a higher speed at a higher altitude.

A VA below VRA causes no warning, because some flight manuals contain it.

## Flaps

The page at `/aircraft/<id>/configurations/<id>/flaps` lists the flap settings of one
configuration. A preset lists them from the setting for the highest speed to the setting
for the landing. A new setting goes to the end of the list, and a changed setting keeps
its place. The ranges of the settings do not depend on this order. Speeds and the mass
use the [display units](settings.md#display-units). No other part of Updraft uses the
flap settings yet.

Each setting has a name and two optional speeds:

- **Best from:** the lowest speed at which the setting gives the best performance. The
  setting is the best one up to the speed at which a faster setting starts. These
  speeds are valid at the reference mass, which has its own row below the list. The
  page does not convert them to another mass.
- **Maximum speed:** the highest permitted speed, which flight manuals call VFE. It is
  the same for all masses.

A bar in each row shows these speeds on the same scale. The green part is the range in
which the setting is the best one. The gray part shows where the setting is permitted,
but another one is better. It shows where the setting overlaps the faster settings. A
red line marks VNE, and the part of a bar above VNE is red. An end of the bar fades when
its speed is not known.

A tap on a setting opens a sheet with its values. **Save** stores them together.
**Remove setting** removes the setting without a confirmation. **Add flap setting**
opens an empty sheet. Each setting needs a name. The maximum speed must be higher than
the speed from which the setting is the best one.

### Warnings

The page only warns about these contradictions, because the pilot changes the values one
at a time:

- A speed is higher than VNE.
- Two settings have the same name. Uppercase and lowercase letters make no difference.
- Two settings are the best ones from the same speed.

### Preset and missing flaps

A configuration stores the complete list with its mass when one value differs from the
preset. A corrected preset value then no longer reaches its flap settings. A button above
the list restores all settings and the mass of the preset. It shows only while they
differ.

The page distinguishes an aircraft without flaps from an aircraft with unknown flaps, in
the same way as for the [water tanks](#water-ballast). For an [unknown
preset](#persistence), the page also says that this version does not know it.

## Masses

The page at `/aircraft/<id>/configurations/<id>/masses` changes the two masses of one
configuration and the arm of the empty aircraft. They use the [display units](settings.md#display-units).

- **Empty mass:** the mass from the weighing report, without removable equipment and trim
  ballast. Many presets have a typical mass of the type. The real mass differs, for example
  because of the instruments. The field is therefore empty until the pilot enters the mass.
  It shows the typical mass as a placeholder, and the page asks the pilot to check it. The
  pilot can confirm it with the same number.
- **Arm of the empty aircraft:** the optional [arm](../../CONTEXT.md) from the weighing
  report. A preset has none. It is only for the [center of
  gravity](flight-setup.md#center-of-gravity).
- **Maximum takeoff mass:** the mass with water.

Updraft saves each value when the pilot leaves the field, like a text on the identity
page. Each mass must be above zero. An empty field restores the value of the preset. The
maximum takeoff mass also has a button for this. Without a value from the preset, an empty
field shows "Not set".

The page only warns when the empty mass is not below the maximum takeoff mass, because the
pilot changes the values one at a time.

For an [unknown preset](#persistence), the page also says that this version does not
know it.

## Center of gravity

The page at `/aircraft/<id>/configurations/<id>/center-of-gravity` changes the limits of the
center of gravity of one configuration. The limits are optional. They are
[arms](../../CONTEXT.md) and can be negative. Masses and arms use the [display
units](settings.md#display-units).

Each pair of limits has a forward and an aft limit. A tap on a pair opens a sheet with its
values, and **Save** stores them together. The aft limit must be behind the forward limit.

- A single pair is valid for all masses.
- With more pairs, each pair belongs to a mass, and all masses are different. When the pilot
  adds the second pair, the sheet also asks for the mass of the first pair.
- When the pilot removes all pairs except one, this pair is valid for all masses again.

Each pair can also have the start of a caution zone. This zone is a part of the permitted
range and ends at the aft limit. Some flight manuals recommend another center of gravity, for
example for a winch launch. The start cannot be outside the limits. A pair without this value
has no zone. The preset of the JS3 has such a zone.

A configuration stores all pairs when one value differs from the preset. A corrected preset
value then no longer reaches its limits. A button beside the heading restores the limits of
the preset. The pilot can remove the last pair only if the preset has no limits.

For the active configuration, the page also shows the [center of gravity with the current
load](flight-setup.md#center-of-gravity). For all other configurations, the chart shows only
the limits.

The arms are on the pages of the parts that they belong to: the [empty aircraft](#masses),
the [seats and the baggage](#seats), the [water tanks](#water-ballast), the
[fuel](#engine), and the [equipment and the trim ballast](#equipment-and-ballast).

## Handicaps

The page at `/aircraft/<id>/configurations/<id>/handicaps` changes the two handicaps of
one configuration. No other part of Updraft uses them yet.

- **DMSt index:** the index of the German gliding championship. WeGlide uses the same
  index.
- **OLC handicap:** the handicap of the Online Contest.

The presets have the values of the official lists. The lists can change each year, so a
new version of Updraft can contain other values. An own value stays the same.

Updraft saves each value when the pilot leaves the field, like a text on the identity
page. It accepts any number above zero. The page shows two decimals, with a decimal
point or a decimal comma. An empty field or the button beside it restores the value of
the preset. Without a value from the preset, an empty field shows "Not set".

For an [unknown preset](#persistence), the page also says that this version does not
know it.

## Adding an aircraft

Several pages below `/aircraft/add` ask one question each. Bars at the top count
the pages that the aircraft needs. Back keeps the answers.

1. **Registration:** Updraft searches the aircraft database on the device while
   the pilot types, and shows the types and competition IDs that it finds. The
   search ignores case and punctuation. It starts at four letters and digits,
   because the database contains incomplete registrations such as "D". Updraft
   stores the registration in capital letters. A registration that is already in
   the list causes a hint.
2. **Type:** Updraft suggests all variants of each family that matches a type in
   the aircraft database. The variants that match the spelling come first. The
   pilot can also open the list of all types. Without a suggestion, this page
   shows the list directly and says why. It gives no reason when the device has
   no aircraft database. The pilot can also continue without a preset.
3. **Name of the type:** only without a preset. The type from the aircraft
   database is filled in. The name is optional.
4. **Configurations:** only when the preset has more than one. The pilot selects
   at least one.
5. **Competition ID:** the pilot enters an ID, uses one from the aircraft
   database, or continues without one.
6. **Radio IDs:** only when the aircraft database has records for the
   registration. The pilot selects each address or continues without one.
7. **Fly it now:** each answer adds the aircraft. An answer with a configuration
   also makes it active.

Updraft then opens the page of the new aircraft. Back returns to the list and
skips the questions. A reload discards the answers, and the pilot starts again.

## Adding a configuration

The button on the page of the aircraft opens a dialog. The new configuration starts
in one of two ways:

- As a copy of another configuration of the aircraft. The copy refers to the same
  preset configuration and has the same own values, so a corrected preset value
  also reaches the copy.
- As a configuration of the preset that the aircraft does not have yet, for
  example after the pilot buys new wing tips. A configuration that refers to the
  preset configuration counts, also with another name.

The dialog selects nothing in advance, so that the pilot does not get the values of
the wrong wing by mistake. With only one possible start, it does not ask.

The new configuration needs a name that no other configuration of the aircraft has.
The dialog fills in the name from the preset, but keeps a name that the pilot
entered. The other configurations keep their names. Nothing is stored before the
pilot taps **Add**.

Updraft then opens the page of the new configuration. The active configuration stays
the same, so the polar in use does not change.

## Polar

Sensor fusion and arrival calculations use the polar of the active configuration with
the current bugs and the [takeoff mass](flight-setup.md#takeoff-mass). A change of the
aircraft updates both immediately. It keeps the bugs and the [water that
fits](#water-in-the-tanks). It also keeps the [load that fits](flight-setup.md#load).

Without a polar, Updraft shows no netto, no relative vario, no arrival heights, no
speed to fly, and no glide ratio. This occurs for an aircraft without a preset and for a
preset that Updraft does not know, until the pilot enters a polar.

## Ownership and updates

The core owns all aircraft and the active selection. The `aircraft` topic
publishes them with the names of their types and configurations. Each change
publishes the topic and requests persistence.

During a [replay](replay.md), normal mode and the replay have the same aircraft, but each
has its own active aircraft and configuration. A change of an aircraft applies to both and
is saved. A selection applies only to the replay.

The shell creates the IDs of aircraft and configurations, because the core is
deterministic. These IDs are UUIDs.

## Persistence

The Tauri shell stores `aircraft.json` in the application configuration
directory, beside `settings.json`. It uses the same atomic background writes as
for the [settings](settings.md#persistence).

A missing file loads the example aircraft. The file remains absent until the
pilot changes the aircraft.

A file that Updraft cannot read, or that is not valid JSON, logs a warning and loads the
example aircraft. In a valid JSON file, an invalid value costs only that value. Updraft logs a
warning for each one, and the app shows no message:

- An invalid single value, for example a mass or one speed, counts as missing. The value from
  the preset applies, or the value is not known.
- Some values belong together: the polar, the water tanks, the flap settings, the equipment,
  the trim ballast, the limits of the center of gravity, the never-exceed speed with its table,
  and the stall speed with its mass. One invalid value makes the complete set count as missing.
  A list without one of its water tanks would look valid but be wrong.
- An aircraft or a configuration without a valid ID is left out.
- Without a valid active selection, the first configuration of the active aircraft becomes the
  active one. If that aircraft is not usable, the first configuration in the file becomes active.
- If no aircraft has a configuration, the example aircraft loads.

Updraft keeps no copy of the file. The next write removes the invalid values permanently.

A file can contain a preset ID that Updraft does not know, for example after a
downgrade. Updraft then logs a warning and keeps the aircraft without preset
values. The stored IDs do not change, so a later version can use them again.
