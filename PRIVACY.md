# Privacy policy

This policy explains which data the Updraft app uses, which data leaves your phone or computer, and
why. It applies to Updraft on Android and on desktop computers.

## Summary

- Updraft has no account, no advertising, and no usage statistics.
- Updraft loads traffic, weather, and maps from external services. These services see your IP
  address. Some of them can also see roughly where you are. Updraft does not send them your exact
  position. On Android, system functions that Updraft uses can also contact Google.
- Updraft does not upload your flights, your name, or your settings. It shares a file only when you
  ask for it. Some other apps on your phone or computer can also read your finished flights. Android
  can include Updraft data in its backup.
- On Android, GPS and the microphone continue in the background until you quit Updraft. The
  microphone measures the engine noise. Updraft saves sound only if you turn this on for debug
  recordings.

The maintainer of Updraft receives no data from the app, only what you send yourself.

## External services

Updraft contacts WeGlide, GitHub, Enroute, EUMETSAT, and ECMWF. Each of them sees your IP address,
the time of the request, and the version of Updraft. Updraft does not send them your name or an ID
of your phone or computer.

Updraft does not control what a service does with this data. See the privacy policies of
[WeGlide](https://docs.weglide.org/legal/privacy_policy.html),
[GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement),
[Enroute](https://akaflieg-freiburg.github.io/enrouteManual/11-appendix/04-privacy.html),
[EUMETSAT](https://www.eumetsat.int/privacy-policy), and [ECMWF](https://www.ecmwf.int/en/privacy).

### WeGlide

- **Purpose:** [WeGlide Live](https://www.weglide.org/live) shows gliders that your own receiver
  cannot find. When you open the details of a glider, Updraft also loads its flight, and the name
  and picture of its pilot if WeGlide has them.
- **Data sent:** The area of the map that you see, with a wide margin. If you are outside this area,
  also a rough area around you. WeGlide can thus see roughly where you are and how you move. When
  you open the details of a glider, Updraft sends its radio ID, which its FLARM or transponder
  transmits, and a rough area around it. This also applies to a glider that only your own receiver
  found.
- **When:** While Updraft runs, also in the background. This is on by default.
- **Turn it off:** Turn off WeGlide Live traffic in the settings.

### Aircraft database on GitHub

- **Purpose:** The aircraft database shows which glider and which pilot belong to a radio ID. It
  contains the data of [FlarmNet](https://www.flarmnet.org/) and similar lists.
- **Data sent:** Nothing about you, your position, or the gliders near you. Updraft downloads the
  complete database from GitHub and searches it on your phone or computer.
- **When:** When Updraft starts, and regularly while it runs.
- **Turn it off:** This is not possible.

### Enroute maps

- **Purpose:** Maps and terrain data are currently loaded from the
  [Enroute](https://akaflieg-freiburg.github.io/enroute/) project of Akaflieg Freiburg.
- **Data sent:** The name of each map that you download, such as a country. Updraft stores the map,
  so the service does not see which part of it you look at.
- **When:** Updraft loads the list of available maps each time it starts. It downloads a map only
  when you ask for it.
- **Turn it off:** This is not possible for the list of maps.

### Weather images from EUMETSAT and ECMWF

- **Purpose:** Satellite images come from [EUMETSAT](https://www.eumetsat.int/). Rain images come
  from servers of EUMETSAT and [ECMWF](https://www.ecmwf.int/).
- **Data sent:** The parts of the weather map that Updraft needs. These are large squares around you
  and in the area that you look at. They show roughly where you are.
- **When:** While the weather view is open. Also while it is closed, if Updraft knows your position,
  so that the images are ready when you need them. This continues when you use another app or the
  screen is off. It is on by default.
- **Turn it off:** Turn off the loading of weather images in the background in the settings. Updraft
  then loads images only while the weather view is open. This still includes the area around you.

### Android and Google

Updraft itself sends no data to Google. But it uses functions of Android that can contact Google:

- Updraft signs IGC files with a key that Android creates. Android can get a certificate for this
  key from Google. This can occur when Updraft starts, also without a flight.
- Updraft shows its screens with a browser component of Android. This component can contact Google
  by itself.
- Android can load data for other functions, such as GPS, from Google or another company.

Updraft does not control these contacts. The [privacy policy of
Google](https://policies.google.com/privacy) tells you more. On a desktop computer, Updraft uses the
browser component of the operating system. This component can also have its own contacts.

### Your connected devices

Updraft connects to the devices that you add, such as a FLARM or a vario. It only reads their data
and sends them nothing. A connection over a network is not encrypted.

## Android permissions

When Updraft starts, it asks for the permissions that are missing. If you deny one, Updraft can ask
again at the next start. You can change your decision at any time in the Android settings.

### Location

- **Purpose:** Updraft uses the GPS of your phone to show your position and to record your flights.
- **When:** GPS starts with the app. It continues in the background and with the screen off, so that
  it does not stop in flight. To stop it, quit Updraft in the Main Menu or in the notification. It
  is not enough to swipe the app away.
- **Without it:** Updraft can still use the position of a connected device, but it writes no IGC
  files. An approximate location is not sufficient.

### Nearby devices

- **Purpose:** Updraft lists the Bluetooth devices that are paired with your phone, and connects to
  those that you add. It does not search for other devices near you.
- **When:** Updraft asks on Android 12 and newer, also if you use no Bluetooth device.
- **Without it:** Bluetooth connections do not work.

### Notifications

- **Purpose:** A notification shows that Updraft runs in the background. You can quit Updraft there.
- **When:** Updraft asks on Android 13 and newer.
- **Without it:** Android hides the notification, but GPS and the microphone still continue in the
  background. You can quit Updraft in the Main Menu.

### Microphone

- **Purpose:** Updraft measures the engine noise level. This helps to detect engine runs, and the
  level is part of the IGC file. This measurement does not save the sound.
- **When:** Updraft asks for this permission if the measurement is on, which is the default. The
  microphone is then in use until you quit Updraft, also on the ground, in the background, and with
  the screen off. You can turn off the measurement in the settings.
- **Without it:** The IGC files have no engine noise level. Updraft can detect engine runs only with
  the level from a connected device.

[Debug recordings](#debug-recordings) can also use the microphone. Updraft then asks when you turn
this on.

### Functions without a question

Android does not ask you about all functions. Without a question, Updraft connects to the internet,
sees if a network is available, keeps the phone awake, continues in the background, and reads the
barometer.

## Data on your phone or computer

Updraft does not encrypt its files. On Android, other apps can read only the files in the [public
folder](#public-folder-on-android). On a desktop computer, other apps can read all files of Updraft.

### Settings and entries

Updraft stores your settings, pilots with their names and weights, aircraft with the weight of the
second person, tasks, targets, connected devices, airspace and waypoint files, and what you enter
about other gliders. Most of this data stays until you change or remove it. You can also [delete all
data](#delete-your-data).

### Flight recording

Updraft records your track from the first position, also on the ground. You cannot turn this off.
Updraft shows the track on the map and uses it for calculations. Only the newest recording stays. It
stays until the next one starts.

### IGC files

Updraft writes an IGC file, the usual file format for glider flights, for each flight. A fast drive
in a car can also look like a flight. You cannot turn off the IGC files. Updraft never deletes them
automatically, but you can delete each one.

### Downloaded data

Updraft stores maps, weather images, the aircraft database, and the tracks of gliders whose details
you opened. Maps stay until you remove them. Updraft replaces or deletes the other data, but only
while you use the app. Weather images can show roughly where you were.

### Log files

Updraft writes technical messages to log files, which help to find errors. For example, they can
contain the model of your phone, the times when you used Updraft, the names of your IGC files, the
addresses of your connected devices, and the rough area where you were. Updraft keeps only a few log
files.

### Public folder on Android

Finished IGC files and [debug recordings](#debug-recordings) are in the public folder, so that you
can copy them without Updraft. File managers, a connected computer, and some other apps can read and
change them.

### Android backup

Android can include Updraft data in its backup, or copy it to a new phone. The backup can be stored
in your Google account. Android can restore it when you install Updraft again. You control the
backup in the Android settings.

### Delete your data

On Android, uninstall Updraft to delete all its data. This also deletes the public folder with your
IGC files. Copies that you shared and a backup can still exist.
On a desktop computer, the data can stay when you remove the app. To delete it, delete the folders
of Updraft yourself.

## Files that you share

Updraft shares a file only when you ask for it. On Android, you choose the app that receives the
file. On a desktop computer, Updraft only shows the file in its folder.

### Content of an IGC file

An IGC file documents a flight. It contains the exact track with times, the task, and on Android the
engine noise level. If you entered them, it also contains the name of the pilot, and the type,
registration, and competition ID of the glider. Some other data might surprise you:

- **Your phone:** The file names the model of your phone and its sensors.
- **A random ID:** The ID is the same in all your files until you delete the Updraft data. It shows
  that the files come from the same installation, also without the name of a pilot.
- **A signature:** The signature shows that nobody changed the file. Its certificates show the exact
  version of the Android software, and that this software is not modified. Some files have no
  signature.

If you upload an IGC file to a contest website, the website can make this data public.

### Content of a log file

You can share [log files](#log-files), for example to report an error. If you attach a log file to a
public report on GitHub, everyone can read it.

## Debug recordings

Debug recordings help with the development of Updraft. Most pilots do not need them. They are off by
default.

- **Content:** A recording contains all data from your connected devices. This data can include your
  exact position, the radio ID of your FLARM, and the positions and radio IDs of gliders near you.
  On Android, a recording also contains the exact GPS positions and the barometer values of your
  phone.
- **Sound:** On Android, a recording can also include the sound from the microphone. This is a
  separate setting, and it is off by default. The sound can include conversations and radio
  messages. Ask everyone on board before you turn it on.
- **When:** Both settings stay on until you turn them off. If debug recordings are on, each start of
  Updraft starts a new recording.
- **Storage:** Updraft deletes old recordings without sound when they use too much space. It never
  deletes recordings with sound automatically. You can delete each recording.

Updraft does not send debug recordings to anyone. You can share them in the same way as IGC files.

## Your rights

The maintainer decides which [external services](#external-services) Updraft contacts, and can thus
be responsible for these requests under the European data protection law (GDPR). The legal basis is
a legitimate interest (Article 6(1)(f) GDPR): to show you traffic, weather, and maps.

**You can object to this use of your data.** Turn off the function in the settings. Requests that
you cannot turn off stop only when you quit Updraft.

If you send a message or a file to the maintainer, the maintainer uses it only to answer you and to
improve Updraft. This is also a legitimate interest. You can ask for a copy of this data, and ask
the maintainer to correct, restrict, or delete it. For data that a service has, ask the service.

You can also complain to a data protection authority, for example in the country where you live.

## Changes to this policy

This policy changes when Updraft changes. GitHub shows [all
versions](https://github.com/Turbo87/updraft/commits/main/PRIVACY.md).

## Contact

[Tobias Bieniek](mailto:tobias@bieniek.cloud) is the maintainer of Updraft and responsible for this
policy.
