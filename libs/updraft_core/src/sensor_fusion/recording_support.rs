use igcfile::{ExtensionValue, Extensions, Timestamp};
use std::time::Duration;

/// Returns the time since midnight UTC at the start of the flight date.
pub fn elapsed(timestamp: Timestamp) -> Duration {
    let nanoseconds = u64::try_from(timestamp.nanoseconds)
        .expect("the recording has no record before the flight date");
    Duration::from_nanos(nanoseconds)
}

/// Reads one typed extension. The recording defines every extension the
/// estimate needs, so a missing or malformed one is a broken test.
pub fn extension<T: ExtensionValue>(extensions: &Extensions) -> T::Value {
    extensions
        .get::<T>()
        .unwrap_or_else(|| panic!("the recording holds a valid {} extension", T::CODE.as_str()))
}
