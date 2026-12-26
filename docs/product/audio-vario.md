# Audio Vario

Status: Current behavior

The audio vario plays a tone that follows the climb of the glider. It is mainly a backup
for a glider whose own vario has failed, for example because its battery is empty. It
therefore also works with only the internal GNSS of the phone.

## Tone

Climb sounds as beeps that get higher and faster. Pilots know this pattern from the varios
in their gliders.

| Climb                | Pitch   | Sound                                     |
| -------------------- | ------- | ----------------------------------------- |
| -5 m/s and less      | 200 Hz  | Continuous tone                           |
| 0 m/s                | 500 Hz  | Continuous tone                           |
| +5 m/s and more      | 1500 Hz | 5.5 beeps per second                      |

The pitch changes linearly between these values. Beeps start above 0.1 m/s with
2.1 beeps per second. Beeps and pauses have the same length. The tone glides to a new
climb with a time constant of 0.2 s.

## Climb

The tone uses the fresh value of the [Vario infobox](flight-data.md#vertical-speed). This is
the vario, or the vertical speed without a current airspeed. When both values are stale,
the audio vario is silent. The tone has no smoothing of its own apart from the glide.

During a [replay](replay.md), the tone follows the replay. It is silent while the replay is
paused, plays faster than the flight, or moves to another time. It also becomes silent when
the clock of the replay [waits for the screen](replay.md#time).

## Setting

The Vario page of the settings turns the audio vario on or off. It is off by default,
because many gliders have a vario with its own sound. The selection is saved across
restarts.

## Output

The tone uses the default audio output of the system. On Android, the media volume sets its
volume. Updraft does not pause or lower the sound of other apps. When the output fails, for
example because the pilot unplugs a headset, Updraft tries to open the default output again
each second. The app shows no message about a missing output.
