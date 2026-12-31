use crate::flight_recording::{RecordingWrite, StoredRecording};
use crate::replay::player::{Player, PlayerData, PlayerStep};
use crate::terrain::{Elevation, ElevationLookups, ElevationTarget};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use updraft_core::{
    AircraftProfiles, AirspaceState, ConnectionSpec, Core, Effect, EnableIgcLog, ExternalDeviceId,
    GetNavigationTarget, GetTasks, IgcLogWrite, Input, NavigationElevation, NavigationTarget,
    Pilots, PinnedTargetElevation, RecordedSample, ReplayStatus, RestartWithSetup,
    RestoreNavigationTarget, RestoreRecording, RestoreTaskActions, RestoreValuesOfTheDay, Sample,
    SettingsSnapshot, StoredSample, TaskAction, TaskPointElevation, TaskTargetElevation,
    TerrainElevation, Timestamp, Topic, TrafficRecords, Update, UtcInstant, UtcTick,
    ValuesOfTheDay,
};

/// Receives every emitted topic. Returns `false` once its consumer is
/// gone, which is how the driver prunes dead subscribers.
pub type Sink = Box<dyn Fn(&Topic) -> bool + Send>;

/// Receives the current value of every topic at the start of a subscription and after each seek of a
/// replay.
pub type StateSink = Box<dyn Fn(Vec<Topic>) + Send>;

pub type StopFn = Box<dyn FnOnce() + Send>;

/// Brings up the transport for a connection the core asked for.
///
/// The `usize` is the index of the device in the device list when the
/// transport opens, counted from 0.
///
/// Injected rather than called directly so the driver carries no
/// dependency on the transport layer and can be tested with a stub.
pub type OpenFn =
    Box<dyn Fn(ExternalDeviceId, ConnectionSpec, usize, DriverHandle) -> StopFn + Send>;

pub type PersistSettingsFn = Box<dyn Fn(SettingsSnapshot) + Send>;

pub type PersistAircraftFn = Box<dyn Fn(AircraftProfiles) + Send>;

pub type PersistPilotsFn = Box<dyn Fn(Pilots) + Send>;

pub type PersistTrafficRecordsFn = Box<dyn Fn(TrafficRecords) + Send>;

pub type PersistValuesOfTheDayFn = Box<dyn Fn(ValuesOfTheDay) + Send>;

pub type RecordFn = Box<dyn Fn(RecordingWrite) + Send>;

pub type WriteIgcLogFn = Box<dyn Fn(IgcLogWrite) + Send>;

/// The state that the shell loaded before the driver starts.
pub struct StoredState {
    pub settings: SettingsSnapshot,
    pub aircraft: AircraftProfiles,
    pub pilots: Pilots,
    pub traffic_records: TrafficRecords,
    pub airspace: AirspaceState,
    /// `None` without usable stored values.
    pub values_of_the_day: Option<ValuesOfTheDay>,
    pub recording: StoredRecording,
    /// `None` when the app writes no IGC files.
    pub igc_log: Option<EnableIgcLog>,
}

#[cfg(test)]
impl Default for StoredState {
    /// The state of a new installation.
    fn default() -> Self {
        Self {
            settings: SettingsSnapshot::default(),
            aircraft: crate::test_support::example_aircraft(),
            pilots: Pilots::new_installation(updraft_core::PilotId(uuid::Uuid::new_v4())),
            traffic_records: TrafficRecords::default(),
            airspace: AirspaceState::none_at_startup(),
            values_of_the_day: None,
            recording: StoredRecording::default(),
            igc_log: None,
        }
    }
}

/// The I/O that the driver does for the core.
pub struct Callbacks {
    pub open: OpenFn,
    pub persist_settings: PersistSettingsFn,
    pub persist_aircraft: PersistAircraftFn,
    pub persist_pilots: PersistPilotsFn,
    pub persist_traffic_records: PersistTrafficRecordsFn,
    pub persist_values_of_the_day: PersistValuesOfTheDayFn,
    pub record: RecordFn,
    pub write_igc_log: WriteIgcLogFn,
    pub elevations: ElevationLookups,
}

#[cfg(test)]
impl Default for Callbacks {
    /// Ignores all effects and has no terrain.
    fn default() -> Self {
        Self {
            open: Box::new(|_, _, _, _| Box::new(|| {})),
            persist_settings: Box::new(|_| {}),
            persist_aircraft: Box::new(|_| {}),
            persist_pilots: Box::new(|_| {}),
            persist_traffic_records: Box::new(|_| {}),
            persist_values_of_the_day: Box::new(|_| {}),
            record: Box::new(|_| {}),
            write_igc_log: Box::new(|_| {}),
            elevations: crate::terrain::Terrain::default().elevation_lookups(),
        }
    }
}

#[derive(Default)]
struct ActiveTransports {
    workers: BTreeMap<ExternalDeviceId, StopFn>,
}

impl ActiveTransports {
    fn open(
        &mut self,
        device_id: ExternalDeviceId,
        spec: ConnectionSpec,
        position: usize,
        handle: DriverHandle,
        open: &OpenFn,
    ) {
        self.close(device_id);
        self.workers
            .insert(device_id, open(device_id, spec, position, handle));
    }

    fn close(&mut self, device_id: ExternalDeviceId) {
        if let Some(stop) = self.workers.remove(&device_id) {
            stop();
        }
    }
}

struct Request<I: Input> {
    input: I,
    reply: oneshot::Sender<I::Response>,
}

trait ErasedInput: Send {
    fn run(self: Box<Self>, driver: &mut DriverState, at: Timestamp);
}

enum Message {
    Input(Box<dyn ErasedInput>),
    /// Without a [`StateSink`], the [`Sink`] receives the current values one by one.
    Subscribe(Option<StateSink>, Sink),
    /// Controls the player of a replay. The driver of normal mode ignores this.
    Player(Box<dyn FnOnce(&mut Player) + Send>),
    Stop,
}

#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq, Eq)]
#[error("driver stopped")]
pub struct DriverStopped;

#[derive(Clone)]
pub struct DriverHandle {
    messages: mpsc::UnboundedSender<Message>,
}

impl DriverHandle {
    #[cfg(test)]
    pub fn stopped() -> Self {
        let (messages, receiver) = mpsc::unbounded_channel();
        drop(receiver);
        Self { messages }
    }

    /// Queues an input and waits until its effects are dispatched. These include the terrain
    /// elevations for its new positions.
    pub async fn send<I: Input>(&self, input: I) -> Result<I::Response, DriverStopped> {
        let (reply, response) = oneshot::channel();
        self.messages
            .send(Message::Input(Box::new(Request { input, reply })))
            .map_err(|_| DriverStopped)?;
        response.await.map_err(|_| DriverStopped)
    }

    /// Queues an input without waiting for its effects. A driver that stopped ignores it.
    pub fn post<I: Input>(&self, input: I) {
        let (reply, _) = oneshot::channel();
        let request = Box::new(Request { input, reply });
        let _ = self.messages.send(Message::Input(request));
    }

    /// Returns `false` after the driver has stopped.
    pub fn is_running(&self) -> bool {
        !self.messages.is_closed()
    }

    /// Registers a sink. It immediately receives the current onboarding
    /// value for each topic. Traffic uses a `TrafficUpdate::Snapshot` update.
    pub fn subscribe(&self, sink: Sink) {
        let _ = self.messages.send(Message::Subscribe(None, sink));
    }

    /// Registers a sink that receives only changes. `state` receives the current values of all
    /// topics in one call before the first change.
    ///
    /// During a seek of a replay, the sink receives only [`Topic::Replay`]. `state` then receives
    /// all topics again.
    pub fn subscribe_with_state(&self, state: StateSink, sink: Sink) {
        let _ = self.messages.send(Message::Subscribe(Some(state), sink));
    }

    /// Controls the player of a replay. The driver of normal mode ignores this.
    pub fn control_player(&self, control: impl FnOnce(&mut Player) + Send + 'static) {
        let _ = self.messages.send(Message::Player(Box::new(control)));
    }

    /// Stops the driver after the messages that already wait. Later inputs fail.
    pub fn stop(&self) {
        let _ = self.messages.send(Message::Stop);
    }
}

impl<I: Input> ErasedInput for Request<I> {
    fn run(self: Box<Self>, driver: &mut DriverState, at: Timestamp) {
        let Request { input, reply } = *self;
        if let Some(setup) = &mut driver.setup {
            setup.apply(input.clone(), at);
        }
        let response = driver.apply(input, at);
        let _ = reply.send(response);
    }
}

/// Runs the steps of a seek between two checks for new messages. They take a few milliseconds.
const SEEK_STEPS: usize = 1_000;

struct Subscriber {
    state: Option<StateSink>,
    sink: Sink,
}

struct DriverState {
    core: Core,
    /// Receives each input of the pilot and no data of the file, so that a replay can go back. See
    /// [`RestartWithSetup`]. It is `None` in normal mode.
    setup: Option<Core>,
    subscribers: Vec<Subscriber>,
    /// Whether a seek runs. Subscribers with a [`StateSink`] then get no changes.
    seeking: bool,
    transports: ActiveTransports,
    callbacks: Callbacks,
    /// The samples that the core still needs with their terrain elevations.
    recorded: Vec<RecordedSample>,
    handle: DriverHandle,
}

impl DriverState {
    fn new(core: Core, mut callbacks: Callbacks, handle: DriverHandle) -> Self {
        // A copied setup can have targets that need a terrain elevation.
        for topic in core.topics() {
            callbacks.elevations.observe(&topic);
        }
        Self {
            core,
            setup: None,
            subscribers: Vec::new(),
            seeking: false,
            transports: ActiveTransports::default(),
            callbacks,
            recorded: Vec::new(),
            handle,
        }
    }

    /// Creates the state of a replay. `setup` has not received data of the file.
    fn replay(mut setup: Core, callbacks: Callbacks, handle: DriverHandle) -> Self {
        let core = setup.apply(RestartWithSetup, Timestamp::default()).response;
        Self {
            setup: Some(setup),
            ..Self::new(core, callbacks, handle)
        }
    }

    fn apply_step(&mut self, step: PlayerStep) {
        let PlayerStep { at, utc, data } = step;
        if let Some(utc) = utc {
            self.apply(UtcTick::new(utc), at);
        }
        for data in data {
            match data {
                PlayerData::Bytes(bytes) => self.apply(bytes, at),
                PlayerData::InternalGps(fix) => self.apply(fix, at),
            }
        }
    }

    /// Runs the seek of the player until its end.
    ///
    /// A new seek replaces the running one, and the other controls apply at once. Returns the inputs
    /// and the subscriptions that arrived in the meantime, or `None` when the driver must stop.
    fn seek(
        &mut self,
        player: &mut Player,
        receiver: &mut mpsc::UnboundedReceiver<Message>,
    ) -> Option<Vec<Message>> {
        let mut waiting = Vec::new();
        // The terrain files of a core that started again, see `ElevationLookups::file_changes()`.
        let mut files = None;
        // The actions of the pilot in the core from before the first rewind.
        let mut actions = None;
        self.seeking = true;
        loop {
            while let Ok(message) = receiver.try_recv() {
                match message {
                    Message::Player(control) => control(player),
                    Message::Stop => return None,
                    Message::Input(_) | Message::Subscribe(..) => waiting.push(message),
                }
            }
            self.publish_status(player);

            if player.must_rewind() || self.terrain_changed_since(files) {
                files = Some(self.callbacks.elevations.file_changes());
                player.rewind();
                let tasks = self.core.apply(GetTasks, player.now()).response;
                actions.get_or_insert(tasks.open.actions);
                self.restart();
            }
            let steps = std::iter::from_fn(|| player.next_seek_step());
            let steps = steps.take(SEEK_STEPS).map(|step| self.apply_step(step));
            if steps.count() < SEEK_STEPS && !self.terrain_changed_since(files) {
                break;
            }
        }
        if let Some(actions) = actions {
            self.restore_actions(actions, player.now());
        }
        self.seeking = false;
        let topics = self.topics(Some(player.finish_seek()));
        for state in self.subscribers.iter().filter_map(|it| it.state.as_ref()) {
            state(topics.clone());
        }
        Some(waiting)
    }

    /// Whether the terrain files changed since `files`, which is `None` when this does not matter.
    fn terrain_changed_since(&self, files: Option<u64>) -> bool {
        files.is_some_and(|files| files != self.callbacks.elevations.file_changes())
    }

    /// Replaces the core of a replay with one that has the setup and no data of the file.
    fn restart(&mut self) {
        let setup = self.setup.as_mut().expect("only a replay goes back");
        self.core = setup.apply(RestartWithSetup, Timestamp::default()).response;
        self.callbacks.elevations.restart();
        for topic in self.core.topics() {
            self.callbacks.elevations.observe(&topic);
            self.publish(&topic);
        }
    }

    /// Brings the actions of the pilot in the task back after the core of a replay started again.
    ///
    /// Without the actions, the core can end the task navigation at another time, so this also brings
    /// the task navigation back.
    fn restore_actions(&mut self, actions: Vec<TaskAction>, at: Timestamp) {
        self.apply(RestoreTaskActions(actions), at);
        let setup = self.setup.as_mut().expect("only a replay goes back");
        let target = setup.apply(GetNavigationTarget, at).response;
        if target == Some(NavigationTarget::Task) {
            let restored = self.apply(RestoreNavigationTarget(target), at);
            restored.expect("the task should be a valid target");
        }
    }

    /// Applies an input, and then the terrain elevations for its recorded samples and its new
    /// positions.
    fn apply<I: Input>(&mut self, input: I, at: Timestamp) -> I::Response {
        let response = self.apply_to_core(input, at);
        self.look_up_elevations(at);
        response
    }

    fn look_up_elevations(&mut self, at: Timestamp) {
        for elevation in self.callbacks.elevations.look_up(at) {
            self.apply_elevation(elevation, at);
        }
    }

    fn apply_elevation(&mut self, elevation: Elevation, at: Timestamp) {
        let Elevation {
            target,
            position,
            meters,
        } = elevation;
        match target {
            ElevationTarget::Ownship => {
                self.apply_to_core(TerrainElevation { position, meters }, at)
            }
            ElevationTarget::Navigation => {
                self.apply_to_core(NavigationElevation { position, meters }, at)
            }
            ElevationTarget::Pin(id) => {
                let input = PinnedTargetElevation {
                    id,
                    position,
                    meters,
                };
                self.apply_to_core(input, at)
            }
            ElevationTarget::TaskPoint(id) => {
                let input = TaskPointElevation {
                    id,
                    position,
                    meters,
                };
                // A free point keeps its first elevation, also after a seek back.
                if let Some(setup) = &mut self.setup {
                    setup.apply(input, at);
                }
                self.apply_to_core(input, at)
            }
            ElevationTarget::TaskTarget => {
                self.apply_to_core(TaskTargetElevation { position, meters }, at)
            }
        }
    }

    fn apply_to_core<I: Input>(&mut self, input: I, at: Timestamp) -> I::Response {
        let Update { effects, response } = self.core.apply(input, at);
        for effect in effects {
            self.dispatch(effect, at);
        }
        for sample in std::mem::take(&mut self.recorded) {
            self.apply_to_core(sample, at);
        }
        response
    }

    /// Stores a sample with the terrain elevation at its position, and keeps both for the core.
    fn record(&mut self, sample: Sample, starts_recording: bool, at: Timestamp) {
        let stored = StoredSample {
            sample,
            terrain_elevation_meters: self.callbacks.elevations.at_sample(&sample, at),
        };
        let write = match starts_recording {
            true => RecordingWrite::StartRecording(stored),
            false => RecordingWrite::RecordSample(stored),
        };
        (self.callbacks.record)(write);
        self.recorded.push(RecordedSample {
            stored,
            starts_recording,
        });
    }

    /// `replay` is the status of the replay, or `None` in normal mode.
    fn subscribe(&mut self, state: Option<StateSink>, sink: Sink, replay: Option<ReplayStatus>) {
        let topics = self.topics(replay);
        match &state {
            Some(state) => state(topics),
            None if !topics.iter().all(&sink) => return,
            None => {}
        }
        self.subscribers.push(Subscriber { state, sink });
    }

    /// Returns the current value of every topic. `replay` is the status of the replay, or `None` in
    /// normal mode.
    ///
    /// The status is first, because the page needs the clock of the replay to apply the traffic.
    fn topics(&self, replay: Option<ReplayStatus>) -> Vec<Topic> {
        let mut topics = vec![Topic::Replay(replay)];
        topics.extend(self.core.topics());
        topics
    }

    fn publish(&mut self, topic: &Topic) {
        self.subscribers.retain(|Subscriber { state, sink }| {
            let waits_for_state = self.seeking && state.is_some();
            waits_for_state || sink(topic)
        });
    }

    /// Publishes a changed status of a replay to all subscribers, also during a seek.
    fn publish_status(&mut self, player: &mut Player) {
        if let Some(status) = player.changed_status() {
            let topic = Topic::Replay(Some(status));
            self.subscribers
                .retain(|subscriber| (subscriber.sink)(&topic));
        }
    }

    /// Handles a message. Returns `false` when the driver must stop.
    fn handle(&mut self, message: Message, clock: &mut Clock) -> bool {
        match message {
            Message::Input(input) => input.run(self, clock.now()),
            Message::Subscribe(state, sink) => self.subscribe(state, sink, clock.replay_status()),
            Message::Player(control) => {
                if let Clock::Replay(player) = clock {
                    control(player);
                }
            }
            Message::Stop => return false,
        }
        true
    }

    fn dispatch(&mut self, effect: Effect, at: Timestamp) {
        match effect {
            Effect::Emit(topic) => {
                self.callbacks.elevations.observe(&topic);
                self.publish(&topic);
            }
            Effect::PersistSettings(snapshot) => (self.callbacks.persist_settings)(snapshot),
            Effect::PersistAircraft(aircraft) => (self.callbacks.persist_aircraft)(aircraft),
            Effect::PersistPilots(pilots) => (self.callbacks.persist_pilots)(pilots),
            Effect::PersistTrafficRecords(records) => {
                (self.callbacks.persist_traffic_records)(records)
            }
            Effect::PersistValuesOfTheDay(values) => {
                (self.callbacks.persist_values_of_the_day)(values)
            }
            Effect::OpenConnection { device_id, spec } => {
                let position = self
                    .core
                    .external_device_position(device_id)
                    .expect("the core opens only listed devices");
                let handle = self.handle.clone();
                self.transports
                    .open(device_id, spec, position, handle, &self.callbacks.open);
            }
            Effect::CloseConnection { device_id } => self.transports.close(device_id),
            Effect::StartRecording(sample) => self.record(sample, true, at),
            Effect::RecordSample(sample) => self.record(sample, false, at),
            Effect::DiscardRecording => (self.callbacks.record)(RecordingWrite::DiscardRecording),
            Effect::SetEngineRunRemoved { start, removed } => {
                (self.callbacks.record)(RecordingWrite::SetEngineRunRemoved { start, removed });
            }
            Effect::IgcLog(write) => (self.callbacks.write_igc_log)(write),
        }
    }
}

/// Supplies the times of the inputs, and the inputs that only depend on time.
enum Clock {
    /// Normal mode uses the clocks of the device.
    Device {
        started: Instant,
        ticker: tokio::time::Interval,
    },
    /// A replay uses its mode clock, see
    /// [ADR 0009](https://github.com/Turbo87/updraft/blob/main/docs/adr/0009-each-mode-has-its-own-clock.md).
    Replay(Box<Player>),
}

impl Clock {
    fn device(tick_interval: Duration) -> Self {
        let mut ticker = tokio::time::interval(tick_interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let started = Instant::now();
        Self::Device { started, ticker }
    }

    fn now(&self) -> Timestamp {
        match self {
            Self::Device { started, .. } => {
                Timestamp::from_millis(started.elapsed().as_millis() as u64)
            }
            Self::Replay(player) => player.now(),
        }
    }

    /// Waits for the next inputs.
    async fn next_step(&mut self) -> PlayerStep {
        match self {
            Self::Device { ticker, .. } => {
                ticker.tick().await;
                PlayerStep {
                    at: self.now(),
                    utc: Some(device_utc()),
                    data: Vec::new(),
                }
            }
            Self::Replay(player) => player.next_step().await,
        }
    }

    fn replay_status(&self) -> Option<ReplayStatus> {
        match self {
            Self::Device { .. } => None,
            Self::Replay(player) => Some(player.status()),
        }
    }
}

fn device_utc() -> UtcInstant {
    UtcInstant::from_offset_date_time(time::OffsetDateTime::now_utc())
}

/// Owns the single mutable [`Core`] and the subscriber list, and drives
/// both.
///
/// Keeping subscribers inside the driver means there is no shared state and
/// therefore no lock, and the current-topics reply needed on subscribe is
/// just a local call.
///
/// The driver of normal mode runs for the lifetime of the process. Holding no
/// handles is an ordinary state, not a reason to stop: a webview between reloads
/// has no subscriber, and a profile with no devices has no transport. Only
/// [`DriverHandle::stop()`] stops a driver, which ends a replay.
pub struct Driver;

impl Driver {
    /// Starts the driver of normal mode on its own thread, so other work of the app does not delay
    /// the inputs.
    ///
    /// The driver restores the stored state before the core starts any transport. `runtime` runs
    /// the tasks of the transports and must outlive the driver.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn start(
        state: StoredState,
        callbacks: Callbacks,
        tick_interval: Duration,
        runtime: Handle,
    ) -> std::io::Result<DriverHandle> {
        let (handle, driver) = Self::create(state, callbacks, tick_interval);
        let thread = std::thread::Builder::new().name("driver".to_owned());
        thread.spawn(move || runtime.block_on(driver))?;
        Ok(handle)
    }

    /// Starts the driver of a replay on its own thread. The playback is paused.
    ///
    /// `setup` has the setup for the replay and the device that supplies the data of the file. It
    /// must not have flight data. `runtime` must outlive the driver.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn start_replay(
        setup: Core,
        callbacks: Callbacks,
        player: Player,
        runtime: Handle,
    ) -> std::io::Result<DriverHandle> {
        let (messages, receiver) = mpsc::unbounded_channel();
        let handle = DriverHandle { messages };
        let state = DriverState::replay(setup, callbacks, handle.clone());
        let thread = std::thread::Builder::new().name("replay-driver".to_owned());
        thread.spawn(move || {
            runtime.block_on(Self::run(state, Clock::Replay(Box::new(player)), receiver))
        })?;
        Ok(handle)
    }

    /// Returns a handle and the future that runs the driver of normal mode.
    fn create(
        state: StoredState,
        callbacks: Callbacks,
        tick_interval: Duration,
    ) -> (DriverHandle, impl Future<Output = ()> + Send + 'static) {
        let StoredState {
            settings,
            aircraft,
            pilots,
            traffic_records,
            airspace,
            values_of_the_day,
            recording,
            igc_log,
        } = state;
        let (sender, receiver) = mpsc::unbounded_channel();
        let handle = DriverHandle { messages: sender };
        let driver_handle = handle.clone();

        let driver = async move {
            let clock = Clock::device(tick_interval);
            let core =
                Core::with_stored_state(settings, aircraft, pilots, traffic_records, airspace);
            let mut state = DriverState::new(core, callbacks, driver_handle);

            let at = Timestamp::from_millis(0);
            let utc = device_utc();
            if let Some(values) = values_of_the_day {
                state.apply(RestoreValuesOfTheDay { values, utc }, at);
            }
            state.apply(UtcTick::new(utc), at);
            let restore = RestoreRecording {
                samples: recording.samples,
                stored_utc: recording.stored_utc,
                utc,
                removed_engine_runs: recording.removed_engine_runs,
            };
            state.apply(restore, at);
            if let Some(igc_log) = igc_log {
                state.apply(igc_log, at);
            }
            state.apply(updraft_core::Start, at);
            Self::run(state, clock, receiver).await;
        };

        (handle, driver)
    }

    /// Handles the steps of the clock, the terrain changes, and the messages until the driver must
    /// stop.
    async fn run(
        mut state: DriverState,
        mut clock: Clock,
        mut receiver: mpsc::UnboundedReceiver<Message>,
    ) {
        loop {
            tokio::select! {
                step = clock.next_step() => state.apply_step(step),
                () = state.callbacks.elevations.changed() => state.look_up_elevations(clock.now()),
                message = receiver.recv() => {
                    // The driver holds its own handle, so `recv()` does not return `None`.
                    if !message.is_some_and(|message| state.handle(message, &mut clock)) {
                        return;
                    }
                }
            }
            let Clock::Replay(player) = &mut clock else {
                continue;
            };
            if player.is_seeking() {
                let Some(waiting) = state.seek(player, &mut receiver) else {
                    return;
                };
                for message in waiting {
                    state.handle(message, &mut clock);
                }
                continue;
            }
            // The status follows the topics of its step, so the shown clock is never ahead of them.
            state.publish_status(player);
        }
    }
}

#[cfg(test)]
pub mod tests;
