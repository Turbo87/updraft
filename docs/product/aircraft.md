# Aircraft

Status: Current behavior

An aircraft refers to an [aircraft preset](../../CONTEXT.md) and has one or more
configurations, for example 15 m and 18 m. One configuration of one aircraft is
active. A new installation has an LS 8 with 15 m as the example aircraft.

An aircraft stores the permanent IDs of its preset and of the preset
configurations. It does not store a copy of the preset values. A corrected
preset value therefore reaches each stored aircraft after an update.

## Identity

Updraft stores these values with each aircraft:

- The registration. Only the example aircraft has none.
- The optional competition ID. It keeps the case that the pilot enters.
- A list of [radio IDs](../../CONTEXT.md), without the kind of each address.
- The optional name of the type. It replaces the name from the preset.

The radio IDs have no effect yet.

## Aircraft list

The Main Menu opens the aircraft list at `/aircraft`. The list is sorted by
registration. Each aircraft shows its tail fin, registration, and type, and its
configurations as buttons. One tap selects the aircraft and the configuration
together. With one configuration, the list shows no configuration name.
Instead, one button selects the aircraft. On the active aircraft, this button
stays and shows "Active", so that the list does not move after a selection.

The edit button opens the page of the aircraft at `/aircraft/<id>`. It links to
the [identity page](#identity-page). The pilot can remove the aircraft there
after a confirmation. The core rejects the removal of the active aircraft, so one
aircraft always remains.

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
  not change the preset.
- **Radio IDs:** the pilot enters six hexadecimal digits. The page asks for the
  IDs of installed devices only, because the ID of a portable device does not
  belong to the aircraft.

Updraft searches the [aircraft database](../../CONTEXT.md) for the stored
registration. The page offers the competition IDs and the radio IDs that it
finds and that the aircraft does not have. One tap adds a value. The type in the
aircraft database shows only beside a radio ID, because the aircraft keeps the
values of its preset. An icon marks each value from the aircraft database.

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
   no aircraft database. Each aircraft needs a preset.
3. **Configurations:** only when the preset has more than one. The pilot selects
   at least one.
4. **Competition ID:** the pilot enters an ID, uses one from the aircraft
   database, or continues without one.
5. **Radio IDs:** only when the aircraft database has records for the
   registration. The pilot selects each address or continues without one.
6. **Fly it now:** each answer adds the aircraft. An answer with a configuration
   also makes it active.

Updraft then opens the page of the new aircraft. Back returns to the list and
skips the questions. A reload discards the answers, and the pilot starts again.

## Polar

Sensor fusion and arrival calculations use the polar of the active
configuration with the current bugs and ballast. A change of the aircraft
updates both immediately and keeps the bugs and the ballast.

Without a polar, Updraft shows no netto, no relative vario, and no arrival
heights. This occurs only for a preset that Updraft does not know.

## Ownership and updates

The core owns all aircraft and the active selection. The `aircraft` topic
publishes them with the names of their types and configurations. Each change
publishes the topic and requests persistence.

The shell creates the IDs of aircraft and configurations, because the core is
deterministic. These IDs are UUIDs.

## Persistence

The Tauri shell stores `aircraft.json` in the application configuration
directory, beside `settings.json`. It uses the same atomic background writes as
for the [settings](settings.md#persistence).

A missing file loads the example aircraft. The file remains absent until the
pilot changes the aircraft.

Updraft renames an unreadable or malformed file to `aircraft.json.broken`, logs
a warning, and loads the example aircraft. The next write therefore does not
destroy the stored data. A later broken file replaces the renamed one. A file
without a valid active selection is malformed. A file without the registration,
the competition ID, the radio IDs, or the name of the type is valid.

A file can contain a preset ID that Updraft does not know, for example after a
downgrade. Updraft then logs a warning and keeps the aircraft without preset
values. The stored IDs do not change, so a later version can use them again.
