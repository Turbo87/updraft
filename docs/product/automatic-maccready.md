# Automatic MacCready

Status: Current behavior

The automatic mode sets MC from the flight. MC is the higher value of the climb average and the final
glide MC, also while the glider circles. The value applies everywhere, as if the
pilot had selected it: to the speed to fly, to all arrival heights, to the
[predicted finish](tasks.md#predicted-finish) of a task, and to the [time plan](tasks.md#time-plan) of an AAT. Updraft has no separate MC for landables.

## Mode

A switch in the [performance sheet](flight-view.md#performance-sheet) turns the mode on or off. A
new MC from the pilot also turns it off, and the value then stays as the pilot set it. The
[MC infobox](flight-view.md#flight-infoboxes) shows what sets the value.

The mode is on by default. It is not a [value of the day](settings.md#values-of-the-day), so it stays
as the pilot left it, also on the next day. In a [replay](replay.md#setup-and-data), it starts as in
normal mode, and a change has no effect on normal mode.

## Climb average

The climb average is the average rate of the climbs in the flight. It begins with the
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

## Final glide MC

The final glide MC uses the spare height to the finish of a task for a higher speed. It is the MC at which
the [arrival height](tasks.md#arrival-height) in the task panel is 0. In an AAT, the route goes through the
[targets](tasks.md#targets) of the areas ahead. The time plan uses MC before its rounding, because MC and the
targets would otherwise move each other back and forth.

- **Conditions:** there is a final glide MC while the glider flies between the start and the finish, and the
  task is the [navigation target](navigation.md). Another navigation target has none, because it can be only a
  point on the way.
- **Not sufficient height:** the final glide MC never lowers MC below the climb average. The arrival height is
  then negative, and the glider usually needs another climb.
- **Last climb:** MC stays at the climb average until the glider reaches the glide path to the finish. It then
  rises with the height. When MC is as high as the climb, a higher altitude gives no earlier finish.
- **After the last turn of an AAT:** the pilot selects the finish as the next point. Until then, the route goes
  back to the target in the last area, so there is usually no final glide MC.
- **Limit:** the value is at most 5 m/s. More spare height shows as a positive arrival height.
- **Smoothing:** the value follows with a time constant of 20 s, because each pull-up changes the height. The
  arrival height is thus near 0, but not exactly 0.

With a high final glide MC, landables look more difficult to reach than with the climb average.

MC has one decimal in m/s. More decimals would only cause more changes of all arrival heights.

## Limits

- Climbs without circling do not count, for example in wave or along a ridge. The average then stays at
  its last value or at 1.0 m/s.
- Shortly before the finish, a few meters of height change the final glide MC by some tenths of m/s.
- At the finish, MC goes back to the climb average in one step. With a finish cylinder, this can be some
  kilometers before the airfield.
- Without a minimum finish height, the glide goes to the center of the finish. In a contest with a finish
  cylinder, MC is thus too low until the pilot enters the minimum finish height.
- After a restart, the final glide MC begins at the climb average again.
- An engine run without a noise level stays undetected, so a climb with it counts.
