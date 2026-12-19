use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum AddAircraftError {
    #[error("The aircraft has no registration")]
    MissingRegistration,
    #[error("The aircraft has no configuration")]
    MissingConfiguration,
    #[error("Unknown aircraft preset")]
    UnknownPreset,
    #[error("The aircraft does not have the active configuration")]
    UnknownConfiguration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("Unknown aircraft or aircraft configuration")]
pub struct UnknownAircraft;

/// The reason why an [`AircraftConfiguration`](crate::AircraftConfiguration) cannot have a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ConfigurationNameError {
    #[error("The aircraft configuration has no name")]
    Missing,
    #[error("Another configuration of the aircraft has this name")]
    Used,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum AddConfigurationError {
    #[error("Unknown aircraft")]
    UnknownAircraft,
    #[error("Unknown aircraft configuration")]
    UnknownConfiguration,
    #[error("Unknown aircraft preset")]
    UnknownPreset,
    #[error(transparent)]
    Name(#[from] ConfigurationNameError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ChangeAircraftError {
    #[error("Unknown aircraft")]
    Unknown,
    #[error("Unknown aircraft configuration")]
    UnknownConfiguration,
    #[error("The aircraft has no registration")]
    MissingRegistration,
    #[error(transparent)]
    ConfigurationName(#[from] ConfigurationNameError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum RemoveAircraftError {
    #[error("Unknown aircraft")]
    Unknown,
    #[error("The active aircraft cannot be removed")]
    Active,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum RemoveConfigurationError {
    #[error("Unknown aircraft or aircraft configuration")]
    Unknown,
    #[error("The active aircraft configuration cannot be removed")]
    Active,
    #[error("The last configuration of an aircraft cannot be removed")]
    Last,
}
