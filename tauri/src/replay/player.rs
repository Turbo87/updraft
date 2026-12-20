use super::timeline::{EventData, Timeline};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;
use updraft_core::{
    Bytes, ExternalDeviceId, InternalGps, Playback, ReplaySeek, ReplayStatus, Timestamp, UtcInstant,
};

/// The time between two UTC ticks on the mode clock, as in normal mode.
const TICK_INTERVAL: Duration = Duration::from_millis(100);

/// The longest single step.
const MAX_SINGLE_STEP: Duration = Duration::from_secs(10);

/// The longest delay of a step that the mode clock catches up.
///
/// A shorter limit would slow the replay for each small delay of the thread. After a longer delay,
/// for example when Android froze the app, the clock continues from its position.
const MAX_CATCH_UP: Duration = Duration::from_millis(250);

/// The longest time that the mode clock runs ahead of the clock that the page has confirmed.
///
/// The status has the clock once per second of flight. At 50x, this limit gives the page 0.2 s of
/// device time for a confirmation.
const MAX_UNCONFIRMED: Duration = Duration::from_secs(10);

/// Plays a file on the mode clock.
///
/// The mode clock moves in steps, from one [`PlayerStep`] to the next. The steps depend only on the
/// file. The core therefore gets the same inputs at the same times in each playback.
pub struct Player {
    file_name: String,
    timeline: Arc<Timeline>,
    /// The devices of the core that deliver the data of the file, in the order of the timeline.
    device_ids: Vec<ExternalDeviceId>,
    /// The position of the last step.
    position: Duration,
    /// The index of the next event.
    next_event: usize,
    next_tick: Duration,
    running: Option<Running>,
    /// The position that a single step must not pass, or `None` when no single step runs.
    step_end: Option<Duration>,
    seek: Option<Seek>,
    /// How many times faster than the flight the file plays.
    speed: NonZeroU32,
    /// The latest position that the page has confirmed.
    confirmed: Duration,
    /// The last status from [`Player::changed_status()`].
    published: Option<ReplayStatus>,
}

/// Moves the player to another position without waiting for the steps.
struct Seek {
    target: Duration,
    /// The position at which the seek to this target started, or zero after a rewind.
    from: Duration,
    /// The position at the start of the seek, which the page shows until the end.
    shown: Duration,
}

impl Seek {
    /// Returns the share of the way to the target at a position, from 0 to 100.
    fn percent(&self, position: Duration) -> u8 {
        let way = self.target.saturating_sub(self.from).as_millis();
        let done = position.saturating_sub(self.from).as_millis();
        // Before a rewind, the way is empty.
        let percent = (done * 100).checked_div(way).unwrap_or_default();
        percent.min(100) as u8
    }
}

/// Connects the mode clock to the device clock while the file plays.
struct Running {
    since: Instant,
    /// The position at the time `since`.
    from: Duration,
}

impl Running {
    /// Runs the mode clock from now on.
    fn from(position: Duration) -> Self {
        Self {
            since: Instant::now(),
            from: position,
        }
    }
}

/// The inputs for the core at one time of the mode clock.
#[derive(Debug)]
pub struct PlayerStep {
    pub at: Timestamp,
    /// The time for a UTC tick. The core needs it before `data`.
    pub utc: Option<UtcInstant>,
    /// All data of the file at this time. Each entry is an input of its own.
    pub data: Vec<PlayerData>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlayerData {
    Bytes(Bytes),
    InternalGps(InternalGps),
}

impl Player {
    /// Creates a paused player at the start of the file.
    pub fn new(
        file_name: String,
        timeline: Arc<Timeline>,
        device_ids: Vec<ExternalDeviceId>,
    ) -> Self {
        Self {
            file_name,
            timeline,
            device_ids,
            position: Duration::ZERO,
            next_event: 0,
            next_tick: Duration::ZERO,
            running: None,
            step_end: None,
            seek: None,
            speed: NonZeroU32::MIN,
            confirmed: Duration::ZERO,
            published: None,
        }
    }

    /// The time of the mode clock.
    pub fn now(&self) -> Timestamp {
        timestamp(self.position)
    }

    /// Starts or pauses the playback. At the end of the file, the player stays paused.
    ///
    /// During a seek, this applies to the playback after the seek.
    pub fn set_playing(&mut self, playing: bool) {
        let running = playing && (self.next_position().is_some() || self.is_seeking());
        if running == self.running.is_some() {
            return;
        }
        self.running = running.then(|| Running::from(self.position));
        self.step_end = None;
    }

    /// Moves a paused player to the next fix, or by 10 s when no fix arrives sooner.
    ///
    /// The mode clock stops only at a tick or an event, so a step of 10 s can be up to 100 ms
    /// shorter. Does nothing during the playback and during a seek.
    pub fn step(&mut self) {
        if self.running.is_some() || self.is_seeking() {
            return;
        }
        let start = self.step_end.unwrap_or(self.position);
        let end = start + MAX_SINGLE_STEP;
        let events = self.timeline.events[self.next_event..].iter();
        let fix = events
            .skip_while(|event| event.at <= start)
            .take_while(|event| event.at <= end)
            .find(|event| event.has_fix);
        self.step_end = Some(fix.map_or(end, |event| event.at));
        self.finish_single_step();
    }

    /// Ends the single step when it has no further tick or event.
    fn finish_single_step(&mut self) {
        let next = self.next_position();
        let continues = |end: &Duration| next.is_some_and(|next| next <= *end);
        self.step_end = self.step_end.filter(continues);
    }

    /// Changes the speed from the current position. A pause keeps the speed.
    pub fn set_speed(&mut self, speed: NonZeroU32) {
        self.speed = speed;
        if let Some(running) = &mut self.running {
            *running = Running::from(self.position);
        }
    }

    /// Reports that the page has applied all topics up to this clock of a status.
    ///
    /// Without this, the topics for a slow page would fill a queue without a limit. A clock after the
    /// position is from before a seek and has no effect.
    pub fn confirm_clock(&mut self, unix_milliseconds: i64) {
        let position = self.position_at(unix_milliseconds);
        if position <= self.position && !self.is_seeking() {
            self.confirmed = self.confirmed.max(position);
        }
    }

    /// Starts a seek to the last step at or before this UTC, or changes the target of the running
    /// one.
    ///
    /// The playback continues after the seek if it runs now. The caller must then take the steps
    /// with [`Player::next_seek_step()`].
    pub fn seek(&mut self, unix_milliseconds: i64) {
        let target = self.position_at(unix_milliseconds);
        let target = target.min(self.timeline.duration());
        let shown = self.seek.as_ref().map_or(self.position, |seek| seek.shown);
        self.seek = Some(Seek {
            target,
            from: self.position,
            shown,
        });
        self.step_end = None;
    }

    pub fn is_seeking(&self) -> bool {
        self.seek.is_some()
    }

    /// Whether the target of the seek is before the position. The caller must then
    /// [rewind](Player::rewind) the player, because the steps only go forward.
    pub fn must_rewind(&self) -> bool {
        let target = self.seek.as_ref().map(|seek| seek.target);
        target.is_some_and(|target| target < self.position)
    }

    /// Returns to the start of the file, for a core that starts again. A seek continues.
    pub fn rewind(&mut self) {
        self.position = Duration::ZERO;
        self.next_event = 0;
        self.next_tick = Duration::ZERO;
        if let Some(seek) = &mut self.seek {
            seek.from = Duration::ZERO;
        }
    }

    /// Moves the mode clock to the next step of the seek. Returns `None` at the target.
    pub fn next_seek_step(&mut self) -> Option<PlayerStep> {
        let target = self.seek.as_ref()?.target;
        let position = self.next_position().filter(|next| *next <= target)?;
        Some(self.take_step(position))
    }

    /// Ends the seek and returns the status for the page, which then also has the new position.
    ///
    /// The page gets this status together with all other topics, so it counts as confirmed.
    pub fn finish_seek(&mut self) -> ReplayStatus {
        self.seek = None;
        self.confirmed = self.position;
        let next = self.next_position();
        self.running = self
            .running
            .take()
            .and(next)
            .map(|_| Running::from(self.position));
        let status = self.status();
        self.published = Some(status.clone());
        status
    }

    /// Waits until the next step is due and moves the mode clock to it.
    ///
    /// The clock also waits when it is too far ahead of the confirmed clock.
    ///
    /// While the player is paused, this completes only during a single step. A caller can drop the
    /// future and lose no step.
    pub async fn next_step(&mut self) -> PlayerStep {
        let limit = self.confirmed + MAX_UNCONFIRMED;
        let position = self.next_position().filter(|position| *position <= limit);
        let position = match (&mut self.running, position) {
            (Some(running), Some(position)) => {
                let due = running.since + (position - running.from) / self.speed.get();
                tokio::time::sleep_until(due).await;
                let delay = due.elapsed();
                if delay > MAX_CATCH_UP {
                    running.since += delay;
                }
                position
            }
            (None, Some(position)) if self.step_end.is_some() => position,
            _ => return std::future::pending().await,
        };

        let step = self.take_step(position);
        if self.next_position().is_none() {
            self.running = None;
        }
        self.finish_single_step();
        step
    }

    /// Moves the mode clock to the position of the next tick or event and returns its inputs.
    fn take_step(&mut self, position: Duration) -> PlayerStep {
        self.position = position;
        let mut step = PlayerStep {
            at: timestamp(position),
            utc: None,
            data: Vec::new(),
        };
        if self.next_tick == position {
            self.next_tick += TICK_INTERVAL;
            step.utc = Some(self.timeline.utc(position));
        }
        // A pause between two events at one position would give another state than a seek.
        let events = self.timeline.events[self.next_event..].iter();
        for event in events.take_while(|event| event.at == position) {
            self.next_event += 1;
            step.data.push(match &event.data {
                EventData::Bytes { device, bytes } => {
                    PlayerData::Bytes(Bytes::new(self.device_ids[*device], bytes.as_ref()))
                }
                EventData::InternalGps(fix) => PlayerData::InternalGps(InternalGps::new(*fix)),
            });
        }
        step
    }

    /// The position of the next tick or event, or `None` at the end of the file.
    fn next_position(&self) -> Option<Duration> {
        let event = self.timeline.events.get(self.next_event);
        let event = event.map(|event| event.at);
        let tick = Some(self.next_tick).filter(|tick| *tick <= self.timeline.duration());
        event.into_iter().chain(tick).min()
    }

    /// Returns the position at a UTC in Unix milliseconds. A UTC before the file gives the start.
    fn position_at(&self, unix_milliseconds: i64) -> Duration {
        let position = unix_milliseconds - self.timeline.start.unix_milliseconds();
        Duration::from_millis(position.try_into().unwrap_or_default())
    }

    pub fn status(&self) -> ReplayStatus {
        let seek = self.seek.as_ref();
        let shown = seek.map_or(self.position, |seek| seek.shown);
        ReplayStatus {
            file_name: self.file_name.clone(),
            unix_milliseconds: self.timeline.utc(shown).unix_milliseconds(),
            seek: seek.map(|seek| ReplaySeek {
                target: self.timeline.utc(seek.target).unix_milliseconds(),
                percent: seek.percent(self.position),
            }),
            playback: match self.running {
                Some(_) => Playback::Playing,
                None if self.is_seeking() || self.next_position().is_some() => Playback::Paused,
                None => Playback::Ended,
            },
            speed: self.speed,
        }
    }

    /// Returns the status after a change that the pilot can see. The clock shows full seconds.
    pub fn changed_status(&mut self) -> Option<ReplayStatus> {
        let status = self.status();
        let visible = |status: &ReplayStatus| {
            let seconds = status.unix_milliseconds.div_euclid(1_000);
            (status.playback, status.speed, status.seek, seconds)
        };
        if self.published.as_ref().map(visible) == Some(visible(&status)) {
            return None;
        }
        self.published = Some(status.clone());
        Some(status)
    }
}

fn timestamp(position: Duration) -> Timestamp {
    Timestamp::from_millis(position.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::super::timeline::Event;
    use super::*;
    use claims::{assert_err, assert_none, assert_ok, assert_some};
    use time::Date;
    use updraft_replay::Replay;

    /// Has fixes at 12:00:00, 12:00:00.250, and 12:00:01.
    const NMEA: &str = "$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
        $GPRMC,120000.25,A,5049.38,N,00611.15,E,45.0,270.0,010126,,,A\r\n\
        $GPRMC,120001.00,A,5049.38,N,00611.14,E,45.0,270.0,010126,,,A\r\n";
    /// 2026-01-01T12:00:00Z
    const START: i64 = 1_767_268_800_000;

    fn player() -> Player {
        player_of(NMEA)
    }

    fn player_of(nmea: &str) -> Player {
        let replay = assert_ok!(Replay::from_nmea(nmea.into(), Date::MIN));
        let timeline = Timeline::from(&replay);
        Player::new(
            "flight.nmea".to_owned(),
            Arc::new(timeline),
            vec![ExternalDeviceId(0)],
        )
    }

    /// Returns the time, the offset of the tick from the start, and whether the step has data.
    async fn step(player: &mut Player) -> (u64, Option<i64>, bool) {
        let step = player.next_step().await;
        let tick = step.utc.map(|utc| utc.unix_milliseconds() - START);
        (step.at.as_millis(), tick, !step.data.is_empty())
    }

    /// Advances a paused player by one single step and returns its position in milliseconds.
    async fn single_step(player: &mut Player) -> u128 {
        player.step();
        assert_eq!(player.status().playback, Playback::Paused);
        let start = Instant::now();
        while player.step_end.is_some() {
            player.next_step().await;
        }
        assert_eq!(start.elapsed(), Duration::ZERO);
        player.position.as_millis()
    }

    async fn assert_waits(player: &mut Player) {
        let wait = Duration::from_secs(3600);
        assert_err!(tokio::time::timeout(wait, player.next_step()).await);
    }

    #[tokio::test(start_paused = true)]
    async fn steps_follow_the_file_times_at_1x() {
        let mut player = player();
        player.set_playing(true);
        let start = Instant::now();

        let mut steps = Vec::new();
        while player.status().playback == Playback::Playing {
            steps.push(step(&mut player).await);
            assert_eq!(start.elapsed(), player.position);
        }

        let mut expected: Vec<_> = (0..=1_000_i64)
            .step_by(100)
            .map(|at| (at as u64, Some(at), [0, 1_000].contains(&at)))
            .collect();
        expected.insert(3, (250, None, true));
        assert_eq!(steps, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn step_has_all_events_at_its_time_in_file_order() {
        let event = |at, device, bytes: &'static str| Event {
            at: Duration::from_millis(at),
            data: EventData::Bytes {
                device,
                bytes: bytes.into(),
            },
            has_fix: false,
        };
        let timeline = Timeline {
            start: UtcInstant::from_unix_milliseconds(START),
            devices: 2,
            events: vec![
                event(0, 1, "a"),
                event(50, 1, "b"),
                event(50, 0, "c"),
                event(50, 1, "d"),
            ],
        };
        let device_ids = vec![ExternalDeviceId(7), ExternalDeviceId(8)];
        let mut player = Player::new(
            "recording.pcapng".to_owned(),
            Arc::new(timeline),
            device_ids,
        );
        player.seek(START + 50);

        let steps = std::iter::from_fn(|| player.next_seek_step());
        let data: Vec<_> = steps.map(|step| step.data).collect();

        let bytes = |id, data: &str| PlayerData::Bytes(Bytes::new(ExternalDeviceId(id), data));
        let last = vec![bytes(8, "b"), bytes(7, "c"), bytes(8, "d")];
        assert_eq!(data, [vec![bytes(8, "a")], last]);
    }

    #[tokio::test(start_paused = true)]
    async fn speed_changes_only_the_pace_of_the_steps() {
        let mut steps = Vec::new();
        for speed in [1, 50] {
            let mut player = player();
            player.set_speed(assert_some!(NonZeroU32::new(speed)));
            player.set_playing(true);
            let start = Instant::now();
            let mut played = Vec::new();
            while player.status().playback == Playback::Playing {
                played.push(step(&mut player).await);
                assert_eq!(start.elapsed(), player.position / speed);
            }
            steps.push(played);
        }
        assert_eq!(steps[0], steps[1]);
    }

    #[tokio::test(start_paused = true)]
    async fn new_speed_applies_from_the_current_position() {
        let mut player = player();
        player.set_playing(true);
        while player.position < Duration::from_millis(500) {
            player.next_step().await;
        }

        player.set_speed(assert_some!(NonZeroU32::new(5)));
        let changed = Instant::now();
        while player.status().playback == Playback::Playing {
            player.next_step().await;
        }
        assert_eq!(changed.elapsed(), Duration::from_millis(100));
    }

    #[tokio::test(start_paused = true)]
    async fn short_delay_does_not_slow_the_clock() {
        let mut player = player();
        player.set_playing(true);
        let start = Instant::now();
        assert_eq!(step(&mut player).await.0, 0);

        tokio::time::advance(Duration::from_millis(250)).await;

        while player.status().playback == Playback::Playing {
            player.next_step().await;
        }
        assert_eq!(start.elapsed(), player.position);
    }

    #[tokio::test(start_paused = true)]
    async fn clock_lags_after_a_long_delay_and_loses_no_step() {
        let mut player = player();
        player.set_playing(true);
        assert_eq!(step(&mut player).await, (0, Some(0), true));

        tokio::time::advance(Duration::from_secs(60)).await;

        assert_eq!(step(&mut player).await, (100, Some(100), false));
        let resumed = Instant::now();
        assert_eq!(step(&mut player).await, (200, Some(200), false));
        assert_eq!(resumed.elapsed(), TICK_INTERVAL);
    }

    #[tokio::test(start_paused = true)]
    async fn clock_waits_for_the_page_and_then_continues_without_a_jump() {
        let mut player = player_of(&NMEA.replace("120001.00", "120100.00"));
        player.set_playing(true);
        while player.position < Duration::from_secs(10) {
            player.next_step().await;
        }
        assert_waits(&mut player).await;
        assert_eq!(player.status().playback, Playback::Playing);

        player.confirm_clock(START + 1_000);
        let resumed = Instant::now();
        while player.position < Duration::from_secs(11) {
            player.next_step().await;
        }
        // The first step was due during the wait.
        assert_eq!(resumed.elapsed(), Duration::from_millis(900));
        assert_waits(&mut player).await;

        // A late confirmation does not move the limit back.
        player.confirm_clock(START);
        player.confirm_clock(START + 1_100);
        assert_eq!(step(&mut player).await, (11_100, Some(11_100), false));
    }

    #[tokio::test(start_paused = true)]
    async fn pause_stops_the_mode_clock_and_loses_no_step() {
        let mut player = player();
        assert_waits(&mut player).await;

        player.set_playing(true);
        assert_eq!(step(&mut player).await, (0, Some(0), true));
        player.set_playing(false);
        assert_waits(&mut player).await;
        assert_eq!(player.now(), Timestamp::from_millis(0));

        player.set_playing(true);
        let resumed = Instant::now();
        assert_eq!(step(&mut player).await, (100, Some(100), false));
        assert_eq!(resumed.elapsed(), TICK_INTERVAL);
    }

    #[tokio::test(start_paused = true)]
    async fn single_step_goes_to_the_next_fix_and_stays_paused() {
        let mut player = player();

        assert_eq!(single_step(&mut player).await, 250);
        assert_waits(&mut player).await;
        assert_eq!(single_step(&mut player).await, 1_000);

        assert_eq!(player.status().playback, Playback::Ended);
        player.step();
        assert_waits(&mut player).await;
    }

    #[tokio::test(start_paused = true)]
    async fn single_step_without_a_fix_within_10_s_goes_to_the_last_tick_in_this_time() {
        let nmea = "$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
            $GPRMC,120005.05,V,,,,,,,010126,,,N\r\n\
            $GPRMC,120010.05,A,5049.38,N,00611.15,E,45.0,270.0,010126,,,A\r\n\
            $GPRMC,120025.00,A,5049.38,N,00611.14,E,45.0,270.0,010126,,,A\r\n";
        let mut player = player_of(nmea);

        let mut positions = Vec::new();
        for _ in 0..4 {
            positions.push(single_step(&mut player).await);
            player.confirm_clock(player.status().unix_milliseconds);
        }
        assert_eq!(positions, [10_000, 10_050, 20_000, 25_000]);
        assert_eq!(player.status().playback, Playback::Ended);
    }

    #[tokio::test(start_paused = true)]
    async fn single_step_does_nothing_during_the_playback_and_play_ends_it() {
        let mut player = player();
        player.set_playing(true);
        player.step();
        assert_none!(player.step_end);

        player.set_playing(false);
        player.step();
        player.set_playing(true);
        let start = Instant::now();
        while player.status().playback == Playback::Playing {
            player.next_step().await;
        }
        assert_eq!(start.elapsed(), Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn playback_ends_on_the_last_fix_and_does_not_start_again() {
        let mut player = player();
        player.set_playing(true);
        while player.status().playback == Playback::Playing {
            player.next_step().await;
        }

        let ended = player.status();
        assert_eq!(ended.unix_milliseconds, START + 1_000);
        assert_eq!(ended.playback, Playback::Ended);
        player.set_playing(true);
        assert_eq!(player.status(), ended);
        assert_waits(&mut player).await;
    }

    #[tokio::test(start_paused = true)]
    async fn status_changes_with_each_second_and_the_playback() {
        let mut player = player();
        assert_eq!(
            assert_some!(player.changed_status()).playback,
            Playback::Paused
        );
        assert_none!(player.changed_status());

        player.set_speed(assert_some!(NonZeroU32::new(2)));
        assert_eq!(assert_some!(player.changed_status()).speed.get(), 2);

        player.set_playing(true);
        assert_eq!(
            assert_some!(player.changed_status()).playback,
            Playback::Playing
        );
        let mut changes = Vec::new();
        while player.status().playback == Playback::Playing {
            player.next_step().await;
            changes.extend(player.changed_status());
        }
        assert_eq!(changes, [player.status()]);
    }

    /// Has a fix each second from 12:00:00 to 12:00:30.
    fn player_for_30_seconds() -> Player {
        let fix = |second| {
            format!("$GPRMC,1200{second:02}.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n")
        };
        player_of(&(0..=30).map(fix).collect::<String>())
    }

    /// Takes all steps of a seek and returns them with the status at its end.
    fn finish_seek(player: &mut Player) -> (Vec<String>, ReplayStatus) {
        if player.must_rewind() {
            player.rewind();
        }
        let steps = std::iter::from_fn(|| player.next_seek_step());
        let steps = steps.map(|step| format!("{step:?}")).collect();
        (steps, player.finish_seek())
    }

    #[tokio::test(start_paused = true)]
    async fn seek_takes_the_steps_of_the_playback_in_both_directions() {
        let mut player = player_for_30_seconds();
        player.set_playing(true);
        let mut played = Vec::new();
        while player.position < Duration::from_secs(5) {
            played.push(format!("{:?}", player.next_step().await));
        }

        let mut player = player_for_30_seconds();
        player.seek(START + 5_000);
        let (forward, status) = finish_seek(&mut player);
        assert_eq!(forward, played);
        assert_eq!(status.unix_milliseconds, START + 5_000);

        player.seek(START + 20_000);
        finish_seek(&mut player);
        // The last step before this time is the tick at 5 s.
        player.seek(START + 5_099);
        let (backward, status) = finish_seek(&mut player);
        assert_eq!(backward, played);
        assert_eq!(status.unix_milliseconds, START + 5_000);
        assert_eq!(status.playback, Playback::Paused);
    }

    #[tokio::test(start_paused = true)]
    async fn seek_shows_the_old_clock_until_its_end() {
        let mut player = player_for_30_seconds();
        player.set_playing(true);
        while player.position < Duration::from_secs(8) {
            player.next_step().await;
        }

        player.seek(START + 20_000);
        player.seek(START + 2_000);
        player.rewind();
        player.next_seek_step();

        let status = player.status();
        assert_eq!(status.unix_milliseconds, START + 8_000);
        assert_eq!(assert_some!(status.seek).target, START + 2_000);
        assert_eq!(status.playback, Playback::Playing);

        let (_, status) = finish_seek(&mut player);
        assert_eq!(status.unix_milliseconds, START + 2_000);
        assert_none!(status.seek);
        assert_none!(player.changed_status());
        // The playback continues from the new position at its speed.
        let start = Instant::now();
        while player.position < Duration::from_secs(4) {
            player.next_step().await;
        }
        assert_eq!(start.elapsed(), Duration::from_secs(2));
    }

    #[tokio::test(start_paused = true)]
    async fn seek_sets_the_limit_for_the_confirmed_clock() {
        for target in [15_000, 3_000] {
            let mut player = player_for_30_seconds();
            player.seek(START + 12_000);
            finish_seek(&mut player);
            player.seek(START + target);
            finish_seek(&mut player);
            // This confirmation was on its way during the seek.
            player.confirm_clock(START + 18_000);

            player.set_playing(true);
            let limit = Duration::from_millis(target as u64 + 10_000);
            while player.position < limit {
                player.next_step().await;
            }
            assert_waits(&mut player).await;
        }
    }

    #[tokio::test(start_paused = true)]
    async fn replay_plays_again_after_a_seek_back_from_the_end() {
        let mut player = player_for_30_seconds();
        player.set_playing(true);
        player.seek(START + 60_000);
        let (_, status) = finish_seek(&mut player);
        assert_eq!(status.unix_milliseconds, START + 30_000);
        assert_eq!(status.playback, Playback::Ended);

        player.seek(START);
        assert_eq!(player.status().playback, Playback::Paused);
        player.set_playing(true);
        let (_, status) = finish_seek(&mut player);

        assert_eq!(status.unix_milliseconds, START);
        assert_eq!(status.playback, Playback::Playing);
        assert_eq!(step(&mut player).await.0, 100);
    }

    #[tokio::test(start_paused = true)]
    async fn seek_ends_a_single_step_and_ignores_a_new_one() {
        let mut player = player_for_30_seconds();
        player.step();
        player.seek(START + 10_000);
        player.step();

        let (_, status) = finish_seek(&mut player);

        assert_eq!(status.unix_milliseconds, START + 10_000);
        assert_waits(&mut player).await;
    }

    #[tokio::test(start_paused = true)]
    async fn seek_reports_its_progress_in_both_directions() {
        let percent = |player: &Player| assert_some!(player.status().seek).percent;
        let advance = |player: &mut Player, seconds| {
            while player.position < Duration::from_secs(seconds) {
                assert_some!(player.next_seek_step());
            }
        };
        let mut player = player_for_30_seconds();
        player.seek(START + 10_000);
        assert_eq!(percent(&player), 0);
        advance(&mut player, 5);
        assert_eq!(percent(&player), 50);

        // The new target starts a new progress from the current position.
        player.seek(START + 25_000);
        assert_eq!(percent(&player), 0);
        advance(&mut player, 10);
        assert_eq!(percent(&player), 25);
        advance(&mut player, 25);
        assert_eq!(percent(&player), 100);

        player.seek(START + 20_000);
        assert_eq!(percent(&player), 0);
        player.rewind();
        advance(&mut player, 15);
        assert_eq!(percent(&player), 75);
    }
}
