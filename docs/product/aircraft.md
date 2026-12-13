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

The radio IDs have no effect yet.

## Aircraft list

The Main Menu opens the aircraft list at `/aircraft`. Each aircraft shows its
tail fin, registration, and type, and its configurations as buttons. One tap
selects the aircraft and the configuration together. With one configuration,
the list shows no configuration name. Instead, one button selects the aircraft,
and the active aircraft has no button.

The edit button opens the page of the aircraft at `/aircraft/<id>`. It shows the
identity and the radio IDs. The pilot can remove the aircraft there after a
confirmation. The core rejects the removal of the active aircraft, so one
aircraft always remains.

The example aircraft shows the registration D-1234 and the word "example"
behind its type. Updraft does not store this registration.

## Polar

Sensor fusion and arrival calculations use the polar of the active
configuration with the current bugs and ballast. A change of the aircraft
updates both immediately and keeps the bugs and the ballast.

Without a polar, Updraft shows no netto, no relative vario, and no arrival
heights. This occurs only for a preset that Updraft does not know.

The Glide page selects the active configuration, see
[Glide settings](settings.md#glide-settings).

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
the competition ID, or the radio IDs is valid.

A file can contain a preset ID that Updraft does not know, for example after a
downgrade. Updraft then logs a warning and keeps the aircraft without preset
values. The stored IDs do not change, so a later version can use them again.
