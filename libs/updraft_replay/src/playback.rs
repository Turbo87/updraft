use bytes::Bytes;
use indicatif::ProgressStyle;
use std::time::Duration;
use tokio::sync::broadcast;
use tracing::{Instrument as _, Span, info, info_span};
use tracing_indicatif::span_ext::IndicatifSpanExt as _;
use updraft_replay::{Replay, ReplayError};

/// Sends the payload of each event to `sender` at its replay position.
///
/// The first pass starts at the position `skip`. With `loop_playback`, the
/// later passes start at zero and the function does not return.
///
/// # Errors
///
/// Returns [`ReplayError::SkipExceedsDuration`] when `skip` is after the last
/// event.
pub async fn play(
    replay: &Replay,
    sender: broadcast::Sender<Bytes>,
    skip: Duration,
    loop_playback: bool,
) -> Result<(), ReplayError> {
    let mut first_pass = true;

    loop {
        let events = if first_pass {
            replay.events_from(skip)?
        } else {
            replay.events()
        };
        let first_time = events[0].at();
        let span = replay_span(replay.duration(), first_time);

        async {
            let mut previous = first_time;
            for event in events {
                tokio::time::sleep(event.at() - previous).await;
                let payload = event.payload().clone();
                info!("{}", String::from_utf8_lossy(payload.as_ref()).trim_end());
                let _ = sender.send(payload);
                set_progress(&Span::current(), event.at(), replay.duration());
                previous = event.at();
            }
        }
        .instrument(span)
        .await;

        if !loop_playback {
            return Ok(());
        }
        first_pass = false;
    }
}

fn replay_span(duration: Duration, position: Duration) -> Span {
    let span = info_span!("replay");
    let style = ProgressStyle::default_bar()
        .template("{msg} {bar:40.cyan/blue}")
        .expect("valid replay progress template");
    span.pb_set_style(&style);
    span.pb_set_length(duration.as_secs());
    set_progress(&span, position, duration);
    span.pb_set_finish_message("Replay completed");
    span
}

fn set_progress(span: &Span, position: Duration, duration: Duration) {
    span.pb_set_position(position.as_secs());
    span.pb_set_message(&format!(
        "{} / {}",
        display_duration(position),
        display_duration(duration),
    ));
}

fn display_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3_600;
    let minutes = total_seconds / 60 % 60;
    let seconds = total_seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use std::assert_matches;
    use updraft_nmea::{Message, Step, parse};

    #[tokio::test(start_paused = true)]
    async fn restarts_lxwp1_cadence_at_time_zero_when_replay_loops() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1347495200000N00700000EA0304801000\n\
             B1347505200000N00700000EA0304801000\n"
        ));
        let (sender, mut receiver) = broadcast::channel(4);
        let playback =
            tokio::spawn(async move { play(&replay, sender, Duration::ZERO, true).await });

        let first = assert_ok!(receiver.recv().await);
        assert_starts_with_lxwp1(&first);

        tokio::time::advance(Duration::from_secs(1)).await;
        let last = assert_ok!(receiver.recv().await);
        let mut input = last.as_ref();
        assert_matches!(parse(&mut input), Step::Frame(Message::Rmc(_)));

        let restarted = assert_ok!(receiver.recv().await);
        assert_starts_with_lxwp1(&restarted);
        playback.abort();
    }

    fn assert_starts_with_lxwp1(mut payload: &[u8]) {
        assert_matches!(parse(&mut payload), Step::Frame(Message::Lxwp1(_)));
    }
}
