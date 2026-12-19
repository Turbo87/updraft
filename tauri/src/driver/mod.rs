use crate::flight_recording::{RecordingWrite, StoredRecording};
use crate::terrain::{Elevation, ElevationLookups, ElevationTarget};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use updraft_core::{
    AircraftProfiles, AirspaceState, ConnectionSpec, Core, Effect, ExternalDeviceId, Input,
    NavigationElevation, Pilots, PinnedTargetElevation, RestoreRecording, RestoreValuesOfTheDay,
    SettingsSnapshot, TerrainElevation, Timestamp, Topic, Update, UtcInstant, UtcTick,
    ValuesOfTheDay,
};

/// Receives every emitted topic. Returns `false` once its consumer is
/// gone, which is how the driver prunes dead subscribers.
pub type Sink = Box<dyn Fn(&Topic) -> bool + Send>;

/// Receives the current value of every topic at the start of a subscription.
pub type StateSink = Box<dyn FnOnce(Vec<Topic>) + Send>;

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

pub type PersistValuesOfTheDayFn = Box<dyn Fn(ValuesOfTheDay) + Send>;

pub type RecordFn = Box<dyn Fn(RecordingWrite) + Send>;

/// The state that the shell loaded before the driver starts.
pub struct StoredState {
    pub settings: SettingsSnapshot,
    pub aircraft: AircraftProfiles,
    pub pilots: Pilots,
    pub airspace: AirspaceState,
    /// `None` without usable stored values.
    pub values_of_the_day: Option<ValuesOfTheDay>,
    pub recording: StoredRecording,
}

#[cfg(test)]
impl Default for StoredState {
    /// The state of a new installation.
    fn default() -> Self {
        Self {
            settings: SettingsSnapshot::default(),
            aircraft: crate::test_support::example_aircraft(),
            pilots: Pilots::new_installation(updraft_core::PilotId(uuid::Uuid::new_v4())),
            airspace: AirspaceState::none_at_startup(),
            values_of_the_day: None,
            recording: StoredRecording::default(),
        }
    }
}

/// The I/O that the driver does for the core.
pub struct Callbacks {
    pub open: OpenFn,
    pub persist_settings: PersistSettingsFn,
    pub persist_aircraft: PersistAircraftFn,
    pub persist_pilots: PersistPilotsFn,
    pub persist_values_of_the_day: PersistValuesOfTheDayFn,
    pub record: RecordFn,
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
            persist_values_of_the_day: Box::new(|_| {}),
            record: Box::new(|_| {}),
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
    pub fn subscribe_with_state(&self, state: StateSink, sink: Sink) {
        let _ = self.messages.send(Message::Subscribe(Some(state), sink));
    }
}

impl<I: Input> ErasedInput for Request<I> {
    fn run(self: Box<Self>, driver: &mut DriverState, at: Timestamp) {
        let Request { input, reply } = *self;
        let response = driver.apply(input, at);
        let _ = reply.send(response);
    }
}

struct DriverState {
    core: Core,
    sinks: Vec<Sink>,
    transports: ActiveTransports,
    callbacks: Callbacks,
    handle: DriverHandle,
}

impl DriverState {
    /// Applies an input and then the terrain elevations for its new positions.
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
        }
    }

    fn apply_to_core<I: Input>(&mut self, input: I, at: Timestamp) -> I::Response {
        let Update { effects, response } = self.core.apply(input, at);
        for effect in effects {
            self.dispatch(effect);
        }
        response
    }

    fn subscribe(&mut self, state: Option<StateSink>, sink: Sink) {
        let topics = self.core.topics();
        match state {
            Some(state) => state(topics),
            None if !topics.iter().all(&sink) => return,
            None => {}
        }
        self.sinks.push(sink);
    }

    fn dispatch(&mut self, effect: Effect) {
        match effect {
            Effect::Emit(topic) => {
                self.callbacks.elevations.observe(&topic);
                self.sinks.retain(|sink| sink(&topic));
            }
            Effect::PersistSettings(snapshot) => (self.callbacks.persist_settings)(snapshot),
            Effect::PersistAircraft(aircraft) => (self.callbacks.persist_aircraft)(aircraft),
            Effect::PersistPilots(pilots) => (self.callbacks.persist_pilots)(pilots),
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
            Effect::StartRecording(sample) => {
                (self.callbacks.record)(RecordingWrite::StartRecording(sample))
            }
            Effect::RecordSample(sample) => {
                (self.callbacks.record)(RecordingWrite::RecordSample(sample))
            }
            Effect::DiscardRecording => (self.callbacks.record)(RecordingWrite::DiscardRecording),
        }
    }
}

/// Owns the single mutable [`Core`] and the subscriber list, and drives
/// both.
///
/// Keeping subscribers inside the driver means there is no shared state and
/// therefore no lock, and the current-topics reply needed on subscribe is
/// just a local call.
///
/// The driver runs for the lifetime of the process. Holding no handles is
/// an ordinary state, not a reason to stop: a webview between reloads has
/// no subscriber, and a profile with no devices has no transport. If
/// stopping ever needs to be possible, it belongs as an explicit
/// [`Message`] variant rather than as a consequence of dropping a handle.
pub struct Driver;

impl Driver {
    /// Starts the driver on its own thread, so other work of the app does not delay the inputs.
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

    /// Returns a handle and the future that runs the driver.
    fn create(
        state: StoredState,
        callbacks: Callbacks,
        tick_interval: Duration,
    ) -> (DriverHandle, impl Future<Output = ()> + Send + 'static) {
        let StoredState {
            settings,
            aircraft,
            pilots,
            airspace,
            values_of_the_day,
            recording,
        } = state;
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let handle = DriverHandle { messages: sender };
        let driver_handle = handle.clone();

        let driver = async move {
            let started = Instant::now();
            let mut state = DriverState {
                core: Core::with_stored_state(settings, aircraft, pilots, airspace),
                sinks: Vec::new(),
                transports: ActiveTransports::default(),
                callbacks,
                handle: driver_handle,
            };
            let mut ticker = tokio::time::interval(tick_interval);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            let at = Timestamp::from_millis(0);
            let utc = UtcInstant::from_offset_date_time(time::OffsetDateTime::now_utc());
            if let Some(values) = values_of_the_day {
                state.apply(RestoreValuesOfTheDay { values, utc }, at);
            }
            state.apply(UtcTick::new(utc), at);
            let restore = RestoreRecording {
                samples: recording.samples,
                stored_utc: recording.stored_utc,
                utc,
            };
            state.apply(restore, at);
            state.apply(updraft_core::Start, at);

            loop {
                let message = tokio::select! {
                    _ = ticker.tick() => {
                        let at = Timestamp::from_millis(started.elapsed().as_millis() as u64);
                        state.apply(
                            UtcTick::new(UtcInstant::from_offset_date_time(
                                time::OffsetDateTime::now_utc(),
                            )),
                            at,
                        );
                        continue;
                    }
                    () = state.callbacks.elevations.changed() => {
                        let at = Timestamp::from_millis(started.elapsed().as_millis() as u64);
                        state.look_up_elevations(at);
                        continue;
                    }
                    received = receiver.recv() => match received {
                        Some(message) => message,
                        // Unreachable while the driver holds its own
                        // handle. Exiting is still the right response if
                        // that ever changes.
                        None => break,
                    },
                };

                match message {
                    Message::Subscribe(state_sink, sink) => state.subscribe(state_sink, sink),
                    Message::Input(input) => {
                        let at = Timestamp::from_millis(started.elapsed().as_millis() as u64);
                        input.run(&mut state, at);
                    }
                }
            }
        };

        (handle, driver)
    }
}

#[cfg(test)]
pub mod tests;
