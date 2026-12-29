use crate::connection::{ConnectionSpec, ExternalDeviceId};
use crate::igc_log::IgcLogWrite;
use crate::settings::SettingsSnapshot;
use crate::topic::Topic;
use crate::{AircraftProfiles, Pilots, Sample, TrafficRecords, UtcInstant, ValuesOfTheDay};

/// A request for work that crosses the process boundary.
///
/// Effects exist only for I/O. Pure derivation stays inline in
/// `Core::apply()`. The shell matches exhaustively, so
/// a new effect cannot be silently ignored.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Publish a topic to the frontend.
    Emit(Topic),
    /// Bring up and keep up a link. The shell owns reconnection and
    /// backoff until a matching [`Effect::CloseConnection`].
    OpenConnection {
        device_id: ExternalDeviceId,
        spec: ConnectionSpec,
    },
    /// Tear a link down and stop reconnecting it.
    CloseConnection {
        device_id: ExternalDeviceId,
    },
    PersistSettings(SettingsSnapshot),
    PersistAircraft(AircraftProfiles),
    PersistPilots(Pilots),
    PersistTrafficRecords(TrafficRecords),
    PersistValuesOfTheDay(ValuesOfTheDay),
    /// Replace the flight recording with a new recording that contains
    /// only this sample.
    ///
    /// The shell stores the terrain elevation at the position of the sample
    /// with it, and returns both as a [`RecordedSample`](crate::RecordedSample)
    /// input before it applies the next input.
    StartRecording(Sample),
    /// Append this sample to the flight recording. The shell handles it like
    /// the sample of [`Effect::StartRecording`].
    RecordSample(Sample),
    /// Delete all samples and removed engine runs of the flight recording.
    DiscardRecording,
    /// Store with the flight recording whether the pilot removed the engine run with this start.
    ///
    /// [`Effect::StartRecording`] and [`Effect::DiscardRecording`] delete all removals.
    SetEngineRunRemoved {
        start: UtcInstant,
        removed: bool,
    },
    /// Change the IGC files. The shell must keep the order.
    IgcLog(IgcLogWrite),
}

impl Effect {
    pub fn emit(topic: Topic) -> Self {
        Self::Emit(topic)
    }

    pub fn open(device_id: ExternalDeviceId, spec: ConnectionSpec) -> Self {
        Self::OpenConnection { device_id, spec }
    }

    pub fn close(device_id: ExternalDeviceId) -> Self {
        Self::CloseConnection { device_id }
    }

    pub fn persist_settings(snapshot: SettingsSnapshot) -> Self {
        Self::PersistSettings(snapshot)
    }
}
