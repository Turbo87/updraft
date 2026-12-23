# Pilot

Status: Current behavior

Updraft has one pilot. The values of the pilot do not depend on the aircraft. A new
installation has a pilot without a name.

The Main Menu shows the name and opens the page at `/pilot`:

- **Name:** optional, with at most 100 characters.
- **Your mass, with parachute:** the default is 85 kg.
- **Usual mass of the second person:** for an aircraft with two seats. The default is
  85 kg.

The masses use the [display units](settings.md#display-units) and must be above zero.
Updraft saves each value when the pilot leaves the field, like a text on the [identity
page](aircraft.md#identity-page).

## Ownership and updates

The core owns a list of pilots and the selection of the active one. The list has one pilot
at present. The `pilots` topic publishes both. Each change publishes the topic and requests
persistence. The shell creates the permanent ID of a pilot, which is a UUID.

## Persistence

The Tauri shell stores `pilots.json` in the application configuration directory. A missing
or unusable file loads the pilot of a new installation. Updraft handles invalid values in the
same way as in the [file with the aircraft](aircraft.md#persistence). An invalid mass loads
the default of 85 kg, and an invalid name counts as missing. Without a valid selection, the
first pilot is active.
