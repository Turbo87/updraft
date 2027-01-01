# Automatic MacCready

Status: Current behavior

The automatic mode sets MC from the climbs of the flight. The value applies everywhere, as if the
pilot had selected it: to the speed to fly, to all arrival heights, and to the
[time plan](tasks.md#time-plan) of an AAT. Updraft has no separate MC for landables.

## Mode

A switch in the [performance sheet](flight-view.md#performance-sheet) turns the mode on or off. A
new MC from the pilot also turns it off, and the value then stays as the pilot set it. The
[MC infobox](flight-view.md#flight-infoboxes) shows what sets the value.

The mode is on by default. It is not a [value of the day](settings.md#values-of-the-day), so it stays
as the pilot left it, also on the next day. In a [replay](replay.md#setup-and-data), it starts as in
normal mode, and a change has no effect on normal mode.

## Climb average

MC is the average rate of the climbs in the flight, with one decimal in m/s. The average begins with the
default of MC, 1.0 m/s. Each new climb then has a share of 30 %, and the average before it has 70 %.
Old climbs thus lose their effect, and one unusual climb changes the average only a little.

- **Climb:** a climb is [circling](flight-state.md) for at least 60 s with a gain of at least 100 m.
  Shorter or lower climbs are often only a search for the thermal.
- **Rate:** the rate is the gain divided by the time of the climb. It includes the time in which the
  pilot centers the thermal.
- **Breaks:** circling again within 40 s continues the same climb.
- **Update:** the average changes when the end of the circling is known, about 15 s after it. It does
  not change during a climb, so the pilot can compare the present climb with MC. After a break, the
  average changes again at the next end of the same climb.
- **Launch and engine:** the launch does not count. A climb with a running
  [engine](flight-state.md) does not count either, unless the pilot [removed](map-inspector.md#engine-run-details)
  the engine run or the active aircraft has no engine.

The average has no lower limit. After weak climbs, MC is low, and landables look easier to reach. The
[arrival reserve](settings.md#glide-settings) is then the only reserve.

Updraft calculates the average from the [flight recording](flight-recording.md), so it is the same after a
restart. A new flight begins without climbs.

## Limits

- Climbs without circling do not count, for example in wave or along a ridge. The average then stays at
  its last value or at 1.0 m/s.
- An engine run without a noise level stays undetected, so a climb with it counts.
