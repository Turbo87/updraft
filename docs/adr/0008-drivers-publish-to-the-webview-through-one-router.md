# Drivers publish to the webview through one router

Normal mode keeps running while an overlay is shown, so two drivers produce
topics for one webview. Each driver publishes into one non-blocking queue. One
router thread reads the queue, forwards only the topics of the shown mode, and
is the only sender to the webview. A hidden driver therefore never waits for
the webview or for the other driver. A wait in the normal driver is not
harmless, because the driver stamps each input when it takes it from its own
queue. A late stamp changes the vario and the other derived values.

The shown mode changes only when the target mode is ready. Until then, the mode
on the screen keeps running and receives all commands. A failed or cancelled
start changes nothing. A switch sends the full state of the target mode first,
and topics of the previous mode do not reach the webview after it. They can arrive
before it, because Tauri has a queue of its own.

## Considered options

- A lock that both drivers share is simpler to describe, but a slow webview then
  delays the hidden driver. In a prototype with 8 ms for each webview send, the
  lock delayed a hidden driver by up to 17.7 ms and the queue by up to 0.1 ms.
  With a blocked webview, the lock stopped the hidden driver.
- An overlay that ends before its replacement is ready uses less memory. Normal
  mode and its alerts then appear for a moment between demo mode and a replay,
  and a broken file ends the demo.

## Consequences

- A command goes to the mode that the pilot saw when they gave it. The shell
  rejects the command when that mode has ended.
- The queue has no size limit. In normal mode, it grows while the webview does not
  accept the topics.
- A replay at 50x can produce topics faster than a slow phone shows them. In a test
  with a throttled webview on an Android emulator, the queue grew until the app
  crashed. The webview therefore confirms each clock of a replay, and the mode clock
  waits when it is 10 s ahead. This wait is harmless, because the mode clock also
  supplies the timestamps of the inputs.
- A seek of a replay applies hours of flight data in a short time. Its topics would fill the
  same queue. During a seek, the webview therefore gets only the status of the replay. At the
  end, it gets the full state of the mode in one message, as after a switch.
- A switch discards the topics of the previous mode that still wait in the queue.
- `Channel::send()` of Tauri 2.13 only adds the message to another queue without a
  limit. The router cannot discard a message there. Tauri keeps the order, so these
  topics of the previous mode arrive before the full state of the target mode.
- During a change from one overlay to another, both overlays exist for a short
  time. Only one of them is shown.
- The prototype simulated the webview. The real webview and a phone are not
  measured.
