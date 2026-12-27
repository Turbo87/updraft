mod climb;
mod correction;
mod identity;
mod ogn;
mod records;
pub mod reference;
mod velocity;

use crate::climb::ClimbEstimates;
use crate::time::Timestamp;
use crate::topic::LatLon;
use crate::{ExternalDeviceId, RadioId, UtcInstant};
use climb::TrafficClimb;
pub use climb::{ClimbSource, TrafficMotion};
pub use correction::FlarmCorrection;
pub use identity::{ReceivedValue, ReceivedValueSource, ReceivedValues, TrafficIdentity};
pub use ogn::OgnReport;
pub use records::{BuddyColor, EnteredValues, TrafficRecord, TrafficRecords};
use serde::Serialize;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::Duration;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_geo::LatLon as GeoLatLon;
use updraft_nmea::{FlarmAircraftType, FlarmAlarmLevel, FlarmIdType, Pflaa, PflamIdentity};
use updraft_units::{Angle, Length, MslAltitude, Speed};

const REFERENCE_HOLD: Duration = Duration::from_secs(2);
pub const STALE_AFTER: Duration = Duration::from_secs(5);
pub const OLD_AFTER: Duration = Duration::from_secs(60);
const REMOVE_AFTER: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrafficTargetIdType {
    Random,
    /// An ICAO address or a fixed FLARM address.
    ///
    /// Both use one address space, so reports with either type can describe the same
    /// aircraft.
    Address,
    Other(u8),
}

impl From<FlarmIdType> for TrafficTargetIdType {
    fn from(id_type: FlarmIdType) -> Self {
        match id_type {
            FlarmIdType::Random => Self::Random,
            FlarmIdType::Icao | FlarmIdType::Flarm => Self::Address,
            FlarmIdType::Other(value) => Self::Other(value),
        }
    }
}

/// The identity of a traffic target.
///
/// The text form is the address with six hexadecimal digits, such as `DD1234`. A random
/// or other type adds a prefix, such as `random:DD1234` or `other:7:DD1234`.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct TrafficTargetId {
    pub id_type: TrafficTargetIdType,
    pub value: u32,
}

impl TrafficTargetId {
    pub fn new(id_type: TrafficTargetIdType, value: u32) -> Self {
        Self { id_type, value }
    }

    /// Returns the address of the aircraft.
    ///
    /// Returns `None` for a random or other ID type, or for a value with more than 24 bits.
    pub fn radio_id(self) -> Option<RadioId> {
        match self.id_type {
            TrafficTargetIdType::Address => RadioId::from_address(self.value),
            TrafficTargetIdType::Random | TrafficTargetIdType::Other(_) => None,
        }
    }
}

impl From<RadioId> for TrafficTargetId {
    fn from(radio_id: RadioId) -> Self {
        Self::new(TrafficTargetIdType::Address, radio_id.address())
    }
}

impl TryFrom<String> for TrafficTargetId {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let invalid = "Invalid traffic ID";
        let (kind, hex) = match value.rsplit_once(':') {
            Some((kind, hex)) => (Some(kind), hex),
            None => (None, value.as_str()),
        };
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid);
        }
        let id_type = match kind {
            None => TrafficTargetIdType::Address,
            Some("random") => TrafficTargetIdType::Random,
            Some(kind) => TrafficTargetIdType::Other(
                kind.strip_prefix("other:")
                    .ok_or(invalid)?
                    .parse()
                    .map_err(|_| invalid)?,
            ),
        };
        Ok(Self::new(
            id_type,
            u32::from_str_radix(hex, 16).map_err(|_| invalid)?,
        ))
    }
}

impl From<TrafficTargetId> for String {
    fn from(id: TrafficTargetId) -> Self {
        id.to_string()
    }
}

impl fmt::Display for TrafficTargetId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.id_type {
            TrafficTargetIdType::Random => write!(formatter, "random:{:06X}", self.value),
            TrafficTargetIdType::Address => write!(formatter, "{:06X}", self.value),
            TrafficTargetIdType::Other(value) => {
                write!(formatter, "other:{value}:{:06X}", self.value)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TrafficType {
    Unknown,
    Glider,
    TowPlane,
    Helicopter,
    Skydiver,
    DropPlane,
    HangGlider,
    Paraglider,
    PistonAircraft,
    JetAircraft,
    Balloon,
    Airship,
    Uav,
    StaticObstacle,
}

impl From<FlarmAircraftType> for TrafficType {
    fn from(aircraft_type: FlarmAircraftType) -> Self {
        match aircraft_type {
            FlarmAircraftType::Unknown | FlarmAircraftType::Other(_) => Self::Unknown,
            FlarmAircraftType::Glider => Self::Glider,
            FlarmAircraftType::TowPlane => Self::TowPlane,
            FlarmAircraftType::Helicopter => Self::Helicopter,
            FlarmAircraftType::Skydiver => Self::Skydiver,
            FlarmAircraftType::DropPlane => Self::DropPlane,
            FlarmAircraftType::HangGlider => Self::HangGlider,
            FlarmAircraftType::Paraglider => Self::Paraglider,
            FlarmAircraftType::PistonAircraft => Self::PistonAircraft,
            FlarmAircraftType::JetAircraft => Self::JetAircraft,
            FlarmAircraftType::Balloon => Self::Balloon,
            FlarmAircraftType::Airship => Self::Airship,
            FlarmAircraftType::Uav => Self::Uav,
            FlarmAircraftType::StaticObstacle => Self::StaticObstacle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TrafficAlarmLevel {
    Unknown,
    None,
    Low,
    Important,
    Urgent,
}

impl From<FlarmAlarmLevel> for TrafficAlarmLevel {
    fn from(alarm_level: FlarmAlarmLevel) -> Self {
        match alarm_level {
            FlarmAlarmLevel::None => Self::None,
            FlarmAlarmLevel::Low => Self::Low,
            FlarmAlarmLevel::Important => Self::Important,
            FlarmAlarmLevel::Urgent => Self::Urgent,
            FlarmAlarmLevel::Other(_) => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrafficTarget {
    pub id: TrafficTargetId,
    pub position: GeoLatLon,
    pub altitude_msl: Option<MslAltitude>,
    /// The source of the altitude, or `None` if the ownship altitude in it is too old.
    pub altitude_source: Option<ClimbSource>,
    pub climb: Option<ClimbEstimates>,
    pub traffic_type: TrafficType,
    pub track: Option<Angle>,
    pub ground_speed: Option<Speed>,
    pub alarm_level: TrafficAlarmLevel,
    pub stale: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StoredTrafficTarget {
    target: TrafficTarget,
    observed_at: Timestamp,
    position_epoch: Option<(ExternalDeviceId, i64)>,
    position_observed_at: Timestamp,
    /// The age of the position when the core received it. It is zero for a direct report.
    position_delay: Duration,
    /// See [`PublishedTrafficTarget::altitude_source_changes`].
    altitude_source_changes: u32,
    /// The time of a WeGlide Live position on the clock of the server, or `None` for a direct
    /// report.
    ogn_utc: Option<UtcInstant>,
    /// The age of the position in minutes, or `None` while the target is not old.
    old_minutes: Option<u64>,
}

/// Whether this report can use the experimental FLARM position correction.
#[derive(Clone, Copy, Debug)]
pub enum TrafficPositionReference {
    Uncorrected,
    Unavailable {
        source: ExternalDeviceId,
    },
    Aligned {
        source: ExternalDeviceId,
        epoch: i64,
    },
}

impl TrafficPositionReference {
    fn source(self) -> Option<ExternalDeviceId> {
        match self {
            Self::Uncorrected => None,
            Self::Unavailable { source } | Self::Aligned { source, .. } => Some(source),
        }
    }

    fn epoch(self) -> Option<i64> {
        match self {
            Self::Aligned { epoch, .. } => Some(epoch),
            _ => None,
        }
    }
}

#[derive(Debug, Default)]
pub struct TrafficState {
    targets: BTreeMap<TrafficTargetId, StoredTrafficTarget>,
    climbs: BTreeMap<TrafficTargetId, TrafficClimb>,
    broadcast_identities: BTreeMap<TrafficTargetId, FlarmBroadcastIdentity>,
    ogn_names: BTreeMap<TrafficTargetId, String>,
    /// The WeGlide Live names for [`Self::last_known_identity()`]. In contrast to `ogn_names`, they
    /// stay after a target leaves the traffic and after the pilot turns WeGlide Live traffic off.
    last_ogn_names: BTreeMap<TrafficTargetId, String>,
    /// The identities of the own aircraft. Their targets are stored but not published.
    own_ids: BTreeSet<TrafficTargetId>,
    records: TrafficRecords,
}

#[derive(Debug, Default, PartialEq)]
pub struct TrafficChanges {
    upserts: BTreeMap<TrafficTargetId, StoredTrafficTarget>,
    removed: BTreeSet<TrafficTargetId>,
}

impl TrafficState {
    pub fn new(records: TrafficRecords) -> Self {
        Self {
            records,
            ..Self::default()
        }
    }

    pub fn records(&self) -> &TrafficRecords {
        &self.records
    }

    /// Returns a change that publishes a target again. It is empty for a target that is not stored.
    pub fn republish(&self, id: TrafficTargetId) -> TrafficChanges {
        let mut changes = TrafficChanges::default();
        if let Some(stored) = self.targets.get(&id) {
            changes.upsert(*stored);
        }
        changes
    }

    pub fn set_records(&mut self, records: TrafficRecords) {
        self.records = records;
    }

    /// Hides the targets with these identities, and shows targets that are not hidden
    /// anymore.
    pub fn set_own_ids(&mut self, own_ids: BTreeSet<TrafficTargetId>) -> TrafficChanges {
        let mut changes = TrafficChanges::default();
        let previous = std::mem::replace(&mut self.own_ids, own_ids);
        for id in previous.symmetric_difference(&self.own_ids) {
            if let Some(stored) = self.targets.get(id) {
                match self.own_ids.contains(id) {
                    true => changes.remove(*id),
                    false => changes.upsert(*stored),
                }
            }
        }
        changes
    }

    pub fn observe_broadcast_identity(
        &mut self,
        id: TrafficTargetId,
        identity: PflamIdentity,
        changes: &mut TrafficChanges,
    ) {
        let changed = match self.broadcast_identities.entry(id) {
            Entry::Occupied(mut entry) => entry.get_mut().update(identity),
            Entry::Vacant(entry) => {
                let Some(identity) = FlarmBroadcastIdentity::new(identity) else {
                    return;
                };
                entry.insert(identity);
                true
            }
        };
        if changed && let Some(stored) = self.targets.get(&id) {
            changes.upsert(*stored);
        }
    }

    pub fn reset_position_epochs(&mut self, device_id: Option<ExternalDeviceId>) {
        for stored in self.targets.values_mut() {
            let source = stored.position_epoch.map(|(source, _)| source);
            if device_id.is_none() || device_id == source {
                stored.position_epoch = None;
            }
        }
    }

    pub fn update_climb(
        &mut self,
        target: &mut TrafficTarget,
        at: Timestamp,
        motion: TrafficMotion,
    ) {
        target.climb =
            target
                .altitude_source
                .zip(target.altitude_msl)
                .and_then(|(source, altitude)| {
                    let meters = altitude.into_inner().as_meters();
                    if !meters.is_finite() {
                        return None;
                    }
                    self.climbs.entry(target.id).or_default().observe(
                        source,
                        at,
                        altitude.into_inner(),
                        motion,
                    )
                });
    }

    pub fn observe(
        &mut self,
        mut target: TrafficTarget,
        at: Timestamp,
        reference: TrafficPositionReference,
        changes: &mut TrafficChanges,
    ) {
        if self
            .targets
            .get(&target.id)
            .is_some_and(|previous| at < previous.observed_at)
        {
            return;
        }
        let mut position_epoch = reference.source().zip(reference.epoch());
        let mut position_observed_at = at;
        if let Some(source) = reference.source()
            && let Some(previous) = self.targets.get(&target.id)
            && let Some((previous_source, previous_epoch)) = previous.position_epoch
            && source == previous_source
            && at >= previous.observed_at
        {
            let hold_missing_reference = reference.epoch().is_none()
                && at.saturating_since(previous.position_observed_at) < REFERENCE_HOLD;
            if reference.epoch() == Some(previous_epoch) || hold_missing_reference {
                target.position = previous.target.position;
                target.track = previous.target.track;
                position_epoch = previous.position_epoch;
                position_observed_at = previous.position_observed_at;
            } else if reference
                .epoch()
                .is_some_and(|epoch| epoch > previous_epoch)
                && at.saturating_since(previous.observed_at) < STALE_AFTER
            {
                let (distance, bearing) =
                    previous.target.position.distance_bearing(target.position);
                // Small steps give an unstable bearing at FLARM's meter resolution.
                if distance >= Length::from_meters(5.) {
                    target.track = Some(bearing);
                }
            }
        }
        target.stale = false;
        let altitude_source_changes = self.count_altitude_source_change(&mut target);
        let stored = StoredTrafficTarget {
            target,
            observed_at: at,
            position_epoch,
            position_observed_at,
            position_delay: Duration::ZERO,
            altitude_source_changes,
            ogn_utc: None,
            old_minutes: None,
        };
        let changed = self
            .targets
            .insert(target.id, stored)
            .is_none_or(|previous| {
                previous.target != target || previous.position_observed_at != position_observed_at
            });
        if changed {
            changes.upsert(stored);
        }
    }

    /// Returns the number of altitude source changes of a target after the report `target`.
    ///
    /// A `target` without an altitude gets the previous source, so that the next altitude from this
    /// source is not a change. An altitude without a source is always a change, because an outdated
    /// ownship altitude makes each altitude of the target wrong by another amount.
    fn count_altitude_source_change(&self, target: &mut TrafficTarget) -> u32 {
        let Some(previous) = self.targets.get(&target.id) else {
            return 0;
        };
        let changes = previous.altitude_source_changes;
        let previous_source = previous.target.altitude_source;
        if target.altitude_msl.is_none() {
            target.altitude_source = previous_source;
            return changes;
        }
        let same = target.altitude_source.is_some() && target.altitude_source == previous_source;
        changes + u32::from(!same)
    }

    /// Uses the name of a WeGlide Live report, and its data if it is better than the current data.
    ///
    /// A direct target keeps its data while it is fresh, and while its position is not older
    /// than the WeGlide Live position. The name does not depend on this, because direct reports
    /// contain no name. A report with a position that is at least one hour old has no effect.
    ///
    /// `server_utc` is the server time when the report arrived.
    pub fn observe_ogn(
        &mut self,
        report: OgnReport,
        server_utc: UtcInstant,
        at: Timestamp,
        changes: &mut TrafficChanges,
    ) {
        let id = TrafficTargetId::from(report.radio_id);
        let delay = server_utc.saturating_since(report.utc);
        if delay >= REMOVE_AFTER {
            return;
        }
        let previous_name = match &report.name {
            Some(name) => {
                self.last_ogn_names.insert(id, name.clone());
                self.ogn_names.insert(id, name.clone())
            }
            None => {
                self.last_ogn_names.remove(&id);
                self.ogn_names.remove(&id)
            }
        };
        let previous = self.targets.get(&id);
        let better = previous.is_none_or(|previous| match previous.ogn_utc {
            Some(utc) => report.utc > utc,
            None => {
                let silence = at.saturating_since(previous.observed_at);
                silence >= STALE_AFTER && delay < previous.position_age(at)
            }
        });
        if !better {
            if let Some(previous) = previous
                && previous_name != report.name
            {
                changes.upsert(*previous);
            }
            return;
        }
        // The server sends no aircraft type, but it sends only gliders.
        let traffic_type = previous
            .map(|stored| stored.target.traffic_type)
            .filter(|traffic_type| *traffic_type != TrafficType::Unknown)
            .unwrap_or(TrafficType::Glider);

        let motion = TrafficMotion {
            gps_time: Some(report.utc.saturating_since(UtcInstant::UNIX_EPOCH)),
            ..TrafficMotion::default()
        };
        let altitude = report.altitude_msl.into_inner();
        let climb = self.climbs.entry(id).or_default();
        let climb = climb.observe(ClimbSource::Ogn, at, altitude, motion);

        let mut target = TrafficTarget {
            id,
            position: report.position,
            altitude_msl: Some(report.altitude_msl),
            altitude_source: Some(ClimbSource::Ogn),
            climb: climb.or(Some(ClimbEstimates::from_reported(report.climb))),
            traffic_type,
            track: Some(report.track.normalized()),
            ground_speed: None,
            alarm_level: TrafficAlarmLevel::None,
            stale: false,
        };
        let altitude_source_changes = self.count_altitude_source_change(&mut target);
        let mut stored = StoredTrafficTarget {
            target,
            observed_at: at,
            position_epoch: None,
            position_observed_at: at,
            position_delay: delay,
            altitude_source_changes,
            ogn_utc: Some(report.utc),
            old_minutes: None,
        };
        stored.update_age(at);
        self.targets.insert(id, stored);
        changes.upsert(stored);
    }

    /// Removes the WeGlide Live targets, and the WeGlide Live names of the direct targets.
    pub fn remove_ogn_targets(&mut self) -> TrafficChanges {
        let mut changes = TrafficChanges::default();
        let names = std::mem::take(&mut self.ogn_names);
        self.targets.retain(|id, stored| {
            let ogn = stored.ogn_utc.is_some();
            if ogn {
                changes.remove(*id);
            } else if names.contains_key(id) {
                changes.upsert(*stored);
            }
            !ogn
        });
        changes
    }

    /// Updates the targets for the time `at` and removes expired ones.
    ///
    /// An old target changes each minute, so that clients can show its age.
    pub fn expire(&mut self, at: Timestamp) -> TrafficChanges {
        self.climbs.retain(|_, climb| !climb.expired(at));
        let mut changes = TrafficChanges::default();
        let mut removed = Vec::new();

        for (id, stored) in &mut self.targets {
            if stored.position_age(at) >= REMOVE_AFTER {
                removed.push(*id);
                continue;
            }
            let previous = *stored;
            stored.update_age(at);
            if *stored != previous {
                changes.upsert(*stored);
            }
        }

        for id in removed {
            self.targets.remove(&id);
            self.ogn_names.remove(&id);
            changes.remove(id);
        }

        changes
    }

    pub fn reset_climb(&mut self) -> TrafficChanges {
        self.climbs.clear();
        let mut changes = TrafficChanges::default();
        for stored in self.targets.values_mut() {
            if stored.target.climb.take().is_some() {
                changes.upsert(*stored);
            }
        }
        changes
    }

    pub fn snapshot(&self) -> Vec<TrafficTarget> {
        self.targets.values().map(|stored| stored.target).collect()
    }

    /// Returns the target with its position age at the time `at`, together with this time.
    pub fn navigation_observation(
        &self,
        id: TrafficTargetId,
        database: &FlarmnetDatabase,
        at: Timestamp,
    ) -> Option<(PublishedTrafficTarget, Timestamp)> {
        let stored = self.targets.get(&id)?;
        Some((self.publish(stored, database, at), at))
    }

    /// Returns the identity of a target, also when the core has no position of it.
    pub fn identity(&self, id: TrafficTargetId, database: &FlarmnetDatabase) -> TrafficIdentity {
        self.combine(id, &self.received_values(id, database))
    }

    /// Returns the values of [`Self::identity()`] without the values that the pilot entered.
    pub fn received_values(
        &self,
        id: TrafficTargetId,
        database: &FlarmnetDatabase,
    ) -> ReceivedValues {
        self.received_with_ogn_name(id, database, self.ogn_names.get(&id))
    }

    /// Returns the identity of a target, also with a WeGlide Live name that is not in
    /// [`Self::identity()`] anymore.
    pub fn last_known_identity(
        &self,
        id: TrafficTargetId,
        database: &FlarmnetDatabase,
    ) -> TrafficIdentity {
        let ogn_name = self.last_ogn_names.get(&id);
        self.combine(id, &self.received_with_ogn_name(id, database, ogn_name))
    }

    /// Returns the name in [`Self::last_known_identity()`].
    pub fn last_known_name(
        &self,
        id: TrafficTargetId,
        database: &FlarmnetDatabase,
    ) -> Option<String> {
        let identity = self.last_known_identity(id, database);
        identity.name().map(Into::into)
    }

    fn combine(&self, id: TrafficTargetId, received: &ReceivedValues) -> TrafficIdentity {
        let radio_id = id.radio_id();
        let entered = radio_id.and_then(|radio_id| self.records.entered_values(radio_id));
        TrafficIdentity::new(received, entered)
    }

    fn received_with_ogn_name(
        &self,
        id: TrafficTargetId,
        database: &FlarmnetDatabase,
        ogn_name: Option<&String>,
    ) -> ReceivedValues {
        let broadcast = self.broadcast_identities.get(&id);
        let address = id.radio_id().map(RadioId::address);
        let record = address.and_then(|address| database.lookup(address));
        ReceivedValues::new(broadcast, record, ogn_name)
    }

    fn publish(
        &self,
        stored: &StoredTrafficTarget,
        database: &FlarmnetDatabase,
        at: Timestamp,
    ) -> PublishedTrafficTarget {
        let id = stored.target.id;
        let received = self.received_values(id, database);
        PublishedTrafficTarget {
            identity: self.combine(id, &received),
            received,
            source: match stored.ogn_utc {
                Some(_) => TrafficSource::Ogn,
                None => TrafficSource::Direct,
            },
            position_age_seconds: stored.position_age(at).as_secs(),
            position_time_milliseconds: stored.position_time_milliseconds(),
            old: stored.old_minutes.is_some(),
            altitude_source_changes: stored.altitude_source_changes,
            ..stored.target.into()
        }
    }

    /// Returns all targets except the own aircraft, with their position age at the time `at`.
    pub fn published_targets(
        &self,
        database: &FlarmnetDatabase,
        at: Timestamp,
    ) -> Vec<PublishedTrafficTarget> {
        self.targets
            .values()
            .filter(|stored| !self.own_ids.contains(&stored.target.id))
            .map(|stored| self.publish(stored, database, at))
            .collect()
    }

    pub fn published_delta(
        &self,
        mut changes: TrafficChanges,
        database: &FlarmnetDatabase,
        at: Timestamp,
    ) -> Option<TrafficDelta> {
        changes.upserts.retain(|id, _| !self.own_ids.contains(id));
        if changes.upserts.is_empty() && changes.removed.is_empty() {
            return None;
        }

        Some(TrafficDelta {
            upserts: changes
                .upserts
                .values()
                .map(|stored| self.publish(stored, database, at))
                .collect(),
            removed: changes
                .removed
                .into_iter()
                .map(|id| id.to_string())
                .collect(),
        })
    }
}

impl TrafficChanges {
    fn upsert(&mut self, stored: StoredTrafficTarget) {
        let id = stored.target.id;
        self.removed.remove(&id);
        self.upserts.insert(id, stored);
    }

    fn remove(&mut self, id: TrafficTargetId) {
        self.upserts.remove(&id);
        self.removed.insert(id);
    }
}

#[derive(Clone, Debug, Default)]
struct FlarmBroadcastIdentity {
    registration: Option<String>,
    pilot_name: Option<String>,
    aircraft_type: Option<String>,
    callsign: Option<String>,
}

impl FlarmBroadcastIdentity {
    fn new(identity: PflamIdentity) -> Option<Self> {
        let mut result = Self::default();
        result.update(identity).then_some(result)
    }

    fn update(&mut self, identity: PflamIdentity) -> bool {
        let (field, value) = match identity {
            PflamIdentity::Registration(value) => (&mut self.registration, value),
            PflamIdentity::PilotName(value) => (&mut self.pilot_name, value),
            PflamIdentity::AircraftType(value) => (&mut self.aircraft_type, value),
            PflamIdentity::Callsign(value) => (&mut self.callsign, value),
            _ => return false,
        };
        if field.as_deref() == Some(&value) {
            return false;
        }
        *field = Some(value.into());
        true
    }
}

/// The origin of the position, altitude, track, ground speed, and climb of a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TrafficSource {
    /// An external device received the aircraft.
    Direct,
    Ogn,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedTrafficTarget {
    pub identity: TrafficIdentity,
    /// The values that `identity` has without the values that the pilot entered.
    pub received: ReceivedValues,
    pub id: String,
    pub source: TrafficSource,
    pub position: LatLon,
    pub altitude_msl_meters: Option<f64>,
    /// How often the source of the altitude has changed since the core first received the target.
    ///
    /// The source changes between direct and WeGlide Live reports, to another external device, and
    /// to another ownship altitude. Each altitude from an outdated ownship altitude is also a
    /// change.
    /// The difference between two altitudes with different counts is not a climb.
    pub altitude_source_changes: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub climb: Option<ClimbEstimates>,
    pub traffic_type: TrafficType,
    pub track_degrees: Option<f64>,
    /// The ground speed in the last report, or `None` if the report does not contain it.
    ///
    /// WeGlide Live reports never contain it. A stale target keeps its last value.
    pub ground_speed_meters_per_second: Option<f64>,
    pub alarm_level: TrafficAlarmLevel,
    pub stale: bool,
    /// Whether the position is at least 60 seconds old. An old target is also stale.
    pub old: bool,
    /// The age of the position when the core published the target.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub position_age_seconds: u64,
    /// The time of the position in milliseconds on the monotonic clock of the core.
    ///
    /// It is negative for a position from before the start of the core. It changes only
    /// with a new position, and not when the core publishes the same position again.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub position_time_milliseconds: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrafficDelta {
    pub upserts: Vec<PublishedTrafficTarget>,
    pub removed: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum TrafficUpdate {
    Snapshot(Vec<PublishedTrafficTarget>),
    Delta(TrafficDelta),
}

impl From<TrafficTarget> for PublishedTrafficTarget {
    fn from(target: TrafficTarget) -> Self {
        Self {
            identity: TrafficIdentity::default(),
            received: ReceivedValues::default(),
            id: target.id.to_string(),
            source: TrafficSource::Direct,
            position: LatLon {
                latitude_degrees: target.position.latitude().as_degrees(),
                longitude_degrees: target.position.longitude().as_degrees(),
            },
            altitude_msl_meters: target
                .altitude_msl
                .map(|altitude| altitude.into_inner().as_meters()),
            altitude_source_changes: 0,
            climb: target.climb,
            traffic_type: target.traffic_type,
            track_degrees: target.track.map(Angle::as_degrees),
            ground_speed_meters_per_second: target.ground_speed.map(Speed::as_meters_per_second),
            alarm_level: target.alarm_level,
            stale: target.stale,
            old: false,
            position_age_seconds: 0,
            position_time_milliseconds: 0,
        }
    }
}

impl StoredTrafficTarget {
    fn position_age(&self, at: Timestamp) -> Duration {
        at.saturating_since(self.position_observed_at) + self.position_delay
    }

    /// Returns the time of the position on the core clock, which is negative before its start.
    fn position_time_milliseconds(&self) -> i64 {
        let observed_at = self.position_observed_at.as_millis() as i64;
        observed_at - self.position_delay.as_millis() as i64
    }

    fn update_age(&mut self, at: Timestamp) {
        let position_age = self.position_age(at);
        // WeGlide Live positions are normally some seconds old when they arrive.
        let stale = match self.ogn_utc {
            Some(_) => position_age >= OLD_AFTER,
            None => at.saturating_since(self.observed_at) >= STALE_AFTER,
        };
        if stale {
            self.target.stale = true;
            // A FLARM device repeats a warning each second while it lasts.
            self.target.alarm_level = TrafficAlarmLevel::None;
        }
        if position_age >= OLD_AFTER {
            self.old_minutes = Some(position_age.as_secs() / 60);
            self.position_epoch = None;
        }
    }
}

pub fn within_wind_range(pflaa: &Pflaa) -> bool {
    let Some((north, east)) = pflaa.relative_north.zip(pflaa.relative_east) else {
        return false;
    };
    let distance = Length::from_meters(north.as_meters().hypot(east.as_meters()));
    distance <= Length::from_kilometers(10.)
        && pflaa
            .relative_vertical
            .is_some_and(|height| height.abs() <= Length::from_meters(1500.))
}

pub fn target_from_pflaa(
    pflaa: &Pflaa,
    ownship_position: GeoLatLon,
    ownship_altitude: Option<MslAltitude>,
) -> Option<TrafficTarget> {
    let id = TrafficTargetId::new(pflaa.id_type?.into(), pflaa.id.as_ref()?.address);
    let relative_north = pflaa.relative_north?;
    let relative_east = pflaa.relative_east?;
    let north_meters = relative_north.as_meters();
    let east_meters = relative_east.as_meters();
    let distance = Length::from_meters(north_meters.hypot(east_meters));
    let bearing = Angle::from_radians(east_meters.atan2(north_meters)).normalized();
    let position = ownship_position.destination(bearing, distance);
    let altitude_msl = ownship_altitude
        .zip(pflaa.relative_vertical)
        .map(|(ownship, relative)| MslAltitude::new(ownship.into_inner() + relative));

    Some(TrafficTarget {
        id,
        position,
        altitude_msl,
        altitude_source: None,
        climb: None,
        traffic_type: pflaa.aircraft_type.into(),
        track: pflaa.track,
        ground_speed: pflaa.ground_speed,
        alarm_level: pflaa.alarm_level.into(),
        stale: false,
    })
}

#[cfg(test)]
mod tests;
