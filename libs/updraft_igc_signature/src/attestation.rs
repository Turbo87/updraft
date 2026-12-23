//! The attestation extension, in which the secure hardware describes the key, the phone, and the app.

use crate::AcceptedApp;
use crate::signed_text::LABEL;
use der::asn1::{Any, ObjectIdentifier, OctetString, SetOfVec};
use der::oid::AssociatedOid;
use der::{Decode, DecodeOwned, Enumerated, Sequence, Tag, TagNumber, ValueOrd};

const ORIGIN: TagNumber = TagNumber(702);
const ROOT_OF_TRUST: TagNumber = TagNumber(704);
const OS_PATCH_LEVEL: TagNumber = TagNumber(706);
const ATTESTATION_APPLICATION_ID: TagNumber = TagNumber(709);

/// The attestation challenge with which the app must create each key.
///
/// It shows that the key is only for signed IGC files.
pub const KEY_CHALLENGE: &str = LABEL;

/// The origin of a key that the secure hardware generated. Other keys come from outside of it.
const GENERATED: u32 = 0;

/// A rule for the key, the phone, or the app that the attestation breaks.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttestationError {
    #[error("the certificate of the key has no attestation")]
    Missing,
    #[error("the attestation of the key is not readable")]
    Malformed,
    /// The secure hardware (TEE) did not make the attestation, or the key is not in it.
    #[error("the key is not in the secure hardware of the phone")]
    SecurityLevel,
    /// The key can exist outside of the secure hardware, because an app imported it.
    #[error("the secure hardware did not generate the key")]
    Origin,
    #[error("the key is not for IGC files")]
    Challenge,
    #[error("the bootloader of the phone is not locked")]
    Unlocked,
    #[error("the phone does not have unchanged Android software")]
    BootState,
    /// The attestation has no app, several apps, or not exactly one signing certificate.
    #[error("the key does not belong to exactly one app with one signing certificate")]
    NotOneApp,
    /// No accepted app has this package and this signing certificate.
    #[error("the app {package:?} is not an official Updraft app")]
    UnknownApp { package: String },
    #[error("the app version {version_code} is older than {minimum}")]
    OldApp { version_code: i64, minimum: i64 },
}

/// The values of a correct attestation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attested {
    pub package: &'static str,
    pub version_code: i64,
    pub security_update: Option<u32>,
}

/// The content of the attestation extension.
///
/// Android documents it as
/// [`KeyDescription`](https://source.android.com/docs/security/features/keystore/attestation#schema).
#[derive(Clone, Debug, Sequence)]
pub struct KeyDescription {
    pub attestation_version: u32,
    pub attestation_security_level: SecurityLevel,
    pub keymint_version: u32,
    pub keymint_security_level: SecurityLevel,
    pub challenge: OctetString,
    pub unique_id: OctetString,
    /// The values that Android supplies.
    pub software_enforced: AuthorizationList,
    /// The values that the secure hardware supplies.
    pub hardware_enforced: AuthorizationList,
}

/// Values with an explicit tag each. Each phone has other tags, so this list can have unknown ones.
pub type AuthorizationList = Vec<Any>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumerated)]
#[repr(u8)]
pub enum SecurityLevel {
    Software = 0,
    TrustedEnvironment = 1,
    StrongBox = 2,
}

#[derive(Clone, Debug, Sequence)]
pub struct RootOfTrust {
    pub verified_boot_key: OctetString,
    pub device_locked: bool,
    pub verified_boot_state: BootState,
    pub verified_boot_hash: Option<OctetString>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumerated)]
#[repr(u8)]
pub enum BootState {
    Verified = 0,
    SelfSigned = 1,
    Unverified = 2,
    Failed = 3,
}

#[derive(Clone, Debug, Sequence)]
pub struct ApplicationId {
    pub packages: SetOfVec<Package>,
    pub certificate_sha256: SetOfVec<OctetString>,
}

#[derive(Clone, Debug, Sequence, ValueOrd)]
pub struct Package {
    pub name: OctetString,
    pub version_code: i64,
}

impl AssociatedOid for KeyDescription {
    const OID: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.11129.2.1.17");
}

impl KeyDescription {
    /// Checks the rules for the key, the phone, and the app.
    pub fn check(&self, accepted_apps: &[AcceptedApp]) -> Result<Attested, AttestationError> {
        let levels = [self.attestation_security_level, self.keymint_security_level];
        if levels != [SecurityLevel::TrustedEnvironment; 2] {
            return Err(AttestationError::SecurityLevel);
        }
        let origin = find::<u32>(&self.hardware_enforced, ORIGIN)?;
        if origin != Some(GENERATED) {
            return Err(AttestationError::Origin);
        }
        if self.challenge.as_bytes() != KEY_CHALLENGE.as_bytes() {
            return Err(AttestationError::Challenge);
        }
        let root_of_trust = find::<RootOfTrust>(&self.hardware_enforced, ROOT_OF_TRUST)?;
        let root_of_trust = root_of_trust.ok_or(AttestationError::BootState)?;
        if !root_of_trust.device_locked {
            return Err(AttestationError::Unlocked);
        }
        if root_of_trust.verified_boot_state != BootState::Verified {
            return Err(AttestationError::BootState);
        }

        let (package, version_code) = self.check_app(accepted_apps)?;
        Ok(Attested {
            package,
            version_code,
            security_update: find(&self.hardware_enforced, OS_PATCH_LEVEL)?,
        })
    }

    /// Returns the package and the version code of the app.
    fn check_app(
        &self,
        accepted_apps: &[AcceptedApp],
    ) -> Result<(&'static str, i64), AttestationError> {
        let id = find::<OctetString>(&self.software_enforced, ATTESTATION_APPLICATION_ID)?;
        let id = id.ok_or(AttestationError::NotOneApp)?;
        let id = ApplicationId::from_der(id.as_bytes()).map_err(|_| AttestationError::Malformed)?;
        let ([package], [certificate]) = (id.packages.as_slice(), id.certificate_sha256.as_slice())
        else {
            return Err(AttestationError::NotOneApp);
        };

        let app = accepted_apps.iter().find(|app| {
            let sha256 = app.certificate_sha256;
            app.package.as_bytes() == package.name.as_bytes()
                && sha256.is_none_or(|sha256| sha256 == certificate.as_bytes())
        });
        let app = app.ok_or_else(|| AttestationError::UnknownApp {
            package: String::from_utf8_lossy(package.name.as_bytes()).into_owned(),
        })?;
        let (version_code, minimum) = (package.version_code, app.minimum_version_code);
        if version_code < minimum {
            return Err(AttestationError::OldApp {
                version_code,
                minimum,
            });
        }
        Ok((app.package, version_code))
    }
}

/// Returns the value with this tag.
///
/// A second value with the same tag is an error, because the two can be different.
fn find<T>(list: &AuthorizationList, number: TagNumber) -> Result<Option<T>, AttestationError>
where
    T: DecodeOwned<Error = der::Error>,
{
    let tag = Tag::ContextSpecific {
        constructed: true,
        number,
    };
    let mut values = list.iter().filter(|value| der::Tagged::tag(*value) == tag);
    let (value, other) = (values.next(), values.next());
    if other.is_some() {
        return Err(AttestationError::Malformed);
    }
    let value = value.map(|value| T::from_der(value.value())).transpose();
    value.map_err(|_| AttestationError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_chain::{
        APP, APP_SHA256, OTHER_SHA256, application_id, key_description, octets, root_of_trust,
        tagged,
    };
    use crate::test_support::assert_no_panic;
    use claims::{assert_err_eq, assert_none, assert_ok, assert_ok_eq};
    use der::Encode;

    fn check(change: impl FnOnce(&mut KeyDescription)) -> Result<Attested, AttestationError> {
        let mut description = key_description();
        change(&mut description);
        let description = KeyDescription::from_der(&description.to_der().unwrap()).unwrap();
        description.check(&[APP])
    }

    /// Replaces the value of the secure hardware with this tag.
    fn replace(description: &mut KeyDescription, number: u32, value: &impl Encode) {
        let new = tagged(number, value);
        let list = &mut description.hardware_enforced;
        let old = list.iter_mut().find(|value| value.header() == new.header());
        *old.unwrap() = new;
    }

    #[test]
    fn accepts_a_correct_attestation() {
        let expected = Attested {
            package: APP.package,
            version_code: 5,
            security_update: Some(202_611),
        };
        assert_ok_eq!(check(|_| {}), expected);
    }

    #[test]
    fn needs_no_date_of_the_security_update() {
        let result = check(|it| _ = it.hardware_enforced.pop());
        assert_none!(assert_ok!(result).security_update);
    }

    #[test]
    fn ignores_unknown_tags() {
        assert_ok!(check(|it| it
            .hardware_enforced
            .push(tagged(9999, &octets(b"new")))));
        assert_ok!(check(|it| it.software_enforced.insert(0, tagged(1, &5u8))));
    }

    #[test]
    fn needs_the_tee_for_the_key_and_the_attestation() {
        for level in [SecurityLevel::Software, SecurityLevel::StrongBox] {
            let result = check(|it| it.attestation_security_level = level);
            assert_err_eq!(result, AttestationError::SecurityLevel);
            let result = check(|it| it.keymint_security_level = level);
            assert_err_eq!(result, AttestationError::SecurityLevel);
        }
    }

    #[test]
    fn needs_a_key_that_the_secure_hardware_generated() {
        for origin in 1..=4u8 {
            let result = check(|it| replace(it, 702, &origin));
            assert_err_eq!(result, AttestationError::Origin);
        }

        // Android can supply any value in the other list.
        let result = check(|it| {
            let origin = it.hardware_enforced.remove(0);
            it.software_enforced.push(origin);
        });
        assert_err_eq!(result, AttestationError::Origin);
    }

    #[test]
    fn needs_the_challenge() {
        for challenge in [&b""[..], b"updraft-igc-2", b"updraft-igc-1\0"] {
            let result = check(|it| it.challenge = octets(challenge));
            assert_err_eq!(result, AttestationError::Challenge);
        }
    }

    #[test]
    fn needs_a_locked_bootloader() {
        let unlocked = RootOfTrust {
            device_locked: false,
            ..root_of_trust()
        };
        let result = check(|it| replace(it, 704, &unlocked));
        assert_err_eq!(result, AttestationError::Unlocked);
    }

    #[test]
    fn needs_a_verified_boot_state() {
        for state in [
            BootState::SelfSigned,
            BootState::Unverified,
            BootState::Failed,
        ] {
            let root_of_trust = RootOfTrust {
                verified_boot_state: state,
                ..root_of_trust()
            };
            let result = check(|it| replace(it, 704, &root_of_trust));
            assert_err_eq!(result, AttestationError::BootState);
        }

        // Android can supply any value in the other list.
        let result = check(|it| {
            let root_of_trust = it.hardware_enforced.remove(1);
            it.software_enforced.push(root_of_trust);
        });
        assert_err_eq!(result, AttestationError::BootState);
    }

    #[test]
    fn needs_exactly_one_app_and_one_signing_certificate() {
        let sha256 = APP_SHA256;
        let lists = [
            vec![],
            application_id(&[], &[sha256]),
            application_id(&[(APP.package, 5)], &[]),
            application_id(&[(APP.package, 5), ("org.example.other", 5)], &[sha256]),
            application_id(&[(APP.package, 5)], &[sha256, OTHER_SHA256]),
        ];
        for list in lists {
            let result = check(|it| it.software_enforced = list);
            assert_err_eq!(result, AttestationError::NotOneApp);
        }
    }

    #[test]
    fn needs_an_accepted_app() {
        for (package, sha256) in [
            ("org.example.other", APP_SHA256),
            ("org.example.app.debug", APP_SHA256),
            (APP.package, OTHER_SHA256),
        ] {
            let list = application_id(&[(package, 5)], &[sha256]);
            let result = check(|it| it.software_enforced = list);
            let package = package.to_owned();
            assert_err_eq!(result, AttestationError::UnknownApp { package });
        }
    }

    #[test]
    fn an_app_without_a_certificate_needs_only_the_package() {
        let app = AcceptedApp {
            certificate_sha256: None,
            ..APP
        };
        let check = |package| {
            let mut description = key_description();
            description.software_enforced = application_id(&[(package, 5)], &[OTHER_SHA256]);
            description.check(&[app])
        };
        assert_ok!(check(APP.package));
        let package = "org.example.other".to_owned();
        assert_err_eq!(check(&package), AttestationError::UnknownApp { package });
    }

    #[test]
    fn needs_the_minimum_version() {
        for (version_code, is_valid) in [(-1, false), (4, false), (5, true), (i64::MAX, true)] {
            let list = application_id(&[(APP.package, version_code)], &[APP_SHA256]);
            let result = check(|it| it.software_enforced = list);
            if is_valid {
                assert_ok!(result);
            } else {
                let minimum = 5;
                let error = AttestationError::OldApp {
                    version_code,
                    minimum,
                };
                assert_err_eq!(result, error);
            }
        }
    }

    #[test]
    fn rejects_a_second_value_with_the_same_tag() {
        for index in 0..2 {
            let result = check(|it| {
                let value = it.hardware_enforced[index].clone();
                it.hardware_enforced.push(value);
            });
            assert_err_eq!(result, AttestationError::Malformed);
        }
    }

    #[test]
    fn cut_or_changed_attestations_do_not_panic() {
        let description = key_description().to_der().unwrap();
        assert_no_panic(&description, |description| {
            if let Ok(description) = KeyDescription::from_der(description) {
                _ = description.check(&[APP]);
            }
        });
    }
}
