//! Generates certificate chains and signed files.

use crate::attestation::{
    ApplicationId, AuthorizationList, BootState, KeyDescription, Package, RootOfTrust,
    SecurityLevel,
};
#[cfg(test)]
use crate::certificates::ChainCertificate;
use crate::certificates::Trust;
use crate::{AcceptedApp, RevokedKeys};
use der::asn1::{Any, BitString, OctetString, SetOfVec, UintRef};
use der::flagset::FlagSet;
use der::oid::db::rfc5912::{ECDSA_WITH_SHA_256, ECDSA_WITH_SHA_384};
use der::oid::{AssociatedOid, ObjectIdentifier};
use der::{Decode, Encode, Sequence, Tag, TagNumber};
use p256::ecdsa::signature::{SignatureEncoding, Signer};
use p256::pkcs8::EncodePublicKey;
use x509_cert::ext::Extension;
use x509_cert::ext::pkix::{BasicConstraints, KeyUsage, KeyUsages};
use x509_cert::name::Name;
use x509_cert::spki::{AlgorithmIdentifierOwned, SubjectPublicKeyInfoOwned};
use x509_cert::time::{Time, Validity};

/// The app of the generated chains.
pub const APP: AcceptedApp = AcceptedApp {
    package: "org.example.app",
    certificate_sha256: Some(APP_SHA256),
    minimum_version_code: 5,
};

/// The first and the last second in which the generated certificates are valid.
pub const VALIDITY: [&str; 2] = ["2026-12-20T00:00:00Z", "2026-12-24T00:00:00Z"];

/// Returns the period between two times such as the ones in [`VALIDITY`].
pub fn validity(times: [&str; 2]) -> Validity {
    let [start, end] = times.map(|time| time.parse::<Time>().unwrap());
    Validity::new(start, end)
}

/// The SHA-256 of the signing certificate of [`APP`].
pub const APP_SHA256: [u8; 32] = [7; 32];

/// The SHA-256 of a signing certificate that no accepted app has.
#[cfg(test)]
pub const OTHER_SHA256: [u8; 32] = [8; 32];

/// A chain like the one of a Galaxy S23.
///
/// The first certificate is the one of the key, and the last one is signed by the root.
pub struct TestChain {
    pub certificates: Vec<TestCertificate>,
    pub root: TestCertificate,
}

#[derive(Clone)]
pub struct TestCertificate {
    pub serial: Vec<u8>,
    pub subject: &'static str,
    /// The name of the issuer. Without it, this is the subject of the next certificate.
    pub issuer: Option<&'static str>,
    pub key: TestKey,
    /// The key that signs the certificate. Without it, this is the key of the next certificate.
    pub signer: Option<TestKey>,
    /// The name of the signature algorithm in the signed part. Without it, this is the correct one.
    pub signed_algorithm: Option<ObjectIdentifier>,
    pub validity: Validity,
    pub extensions: Vec<Extension>,
}

/// A private key from one repeated byte.
#[derive(Clone, Copy)]
pub enum TestKey {
    P256(u8),
    P384(u8),
}

#[derive(Sequence)]
struct Tbs<'a> {
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT")]
    version: u8,
    serial: UintRef<'a>,
    signature: AlgorithmIdentifierOwned,
    issuer: Name,
    validity: Validity,
    subject: Name,
    key: SubjectPublicKeyInfoOwned,
    #[asn1(context_specific = "3", tag_mode = "EXPLICIT")]
    extensions: Vec<Extension>,
}

#[derive(Sequence)]
struct Signed {
    tbs: Any,
    algorithm: AlgorithmIdentifierOwned,
    signature: BitString,
}

impl Default for TestChain {
    fn default() -> Self {
        let certificate = |serial: u8, subject, key, extensions| TestCertificate {
            serial: vec![serial],
            subject,
            issuer: None,
            key,
            signer: None,
            signed_algorithm: None,
            validity: validity(VALIDITY),
            extensions,
        };
        let leaf = vec![
            usage(KeyUsages::DigitalSignature),
            attestation(&key_description()),
        ];
        let ca = vec![usage(KeyUsages::KeyCertSign), constraints(true, None)];
        let ca = |serial, subject, key| certificate(serial, subject, key, ca.clone());
        Self {
            certificates: vec![
                certificate(1, "CN=Android Keystore Key", TestKey::P384(1), leaf),
                ca(2, "CN=0123,O=TEE", TestKey::P256(2)),
                ca(3, "CN=Droid CA3,O=Google LLC", TestKey::P256(3)),
                ca(4, "CN=Droid CA2,O=Google LLC", TestKey::P384(4)),
            ],
            root: ca(5, "CN=Test Root", TestKey::P384(5)),
        }
    }
}

impl TestChain {
    pub fn root(&self) -> x509_cert::Certificate {
        x509_cert::Certificate::from_der(&self.root.sign(&self.root)).unwrap()
    }

    /// Returns the certificates below the root in DER form.
    pub fn sign(&self) -> Vec<Vec<u8>> {
        let issuers = self.certificates.iter().skip(1).chain([&self.root]);
        let certificates = self.certificates.iter().zip(issuers);
        certificates
            .map(|(certificate, issuer)| certificate.sign(issuer))
            .collect()
    }
}

#[cfg(test)]
impl TestChain {
    /// Returns a chain with another attestation.
    pub fn with_attestation(change: impl FnOnce(&mut KeyDescription)) -> Self {
        let mut description = key_description();
        change(&mut description);
        let mut chain = Self::default();
        chain.certificates[0].extensions[1] = attestation(&description);
        chain
    }

    /// Returns a file with this text and its `G` records.
    pub fn sign_file(&self, text: &str) -> Vec<u8> {
        let message = crate::signed_message(text.as_bytes());
        let signature = self.certificates[0].key.sign(message.as_bytes());
        let records = crate::g_records(&signature, &self.sign());
        (text.to_owned() + &records).into_bytes()
    }
}

impl TestCertificate {
    fn sign(&self, issuer: &Self) -> Vec<u8> {
        let signer = self.signer.unwrap_or(issuer.key);
        let algorithm = AlgorithmIdentifierOwned {
            oid: signer.algorithm(),
            parameters: None,
        };
        let tbs = Tbs {
            version: 2,
            serial: UintRef::new(&self.serial).unwrap(),
            signature: AlgorithmIdentifierOwned {
                oid: self.signed_algorithm.unwrap_or(algorithm.oid),
                parameters: None,
            },
            issuer: self.issuer.unwrap_or(issuer.subject).parse().unwrap(),
            validity: self.validity,
            subject: self.subject.parse().unwrap(),
            key: self.key.public_key(),
            extensions: self.extensions.clone(),
        };
        let tbs = tbs.to_der().unwrap();
        let signature = BitString::from_bytes(&signer.sign(&tbs)).unwrap();
        let tbs = Any::from_der(&tbs).unwrap();
        Signed {
            tbs,
            algorithm,
            signature,
        }
        .to_der()
        .unwrap()
    }
}

impl TestKey {
    fn algorithm(self) -> ObjectIdentifier {
        match self {
            Self::P256(_) => ECDSA_WITH_SHA_256,
            Self::P384(_) => ECDSA_WITH_SHA_384,
        }
    }

    fn public_key(self) -> SubjectPublicKeyInfoOwned {
        let key = match self {
            Self::P256(byte) => p256_key(byte).verifying_key().to_public_key_der(),
            Self::P384(byte) => p384_key(byte).verifying_key().to_public_key_der(),
        };
        SubjectPublicKeyInfoOwned::from_der(key.unwrap().as_bytes()).unwrap()
    }

    /// Returns a signature in DER form.
    pub fn sign(self, message: &[u8]) -> Vec<u8> {
        match self {
            Self::P256(byte) => {
                let signature: p256::ecdsa::DerSignature = p256_key(byte).sign(message);
                signature.to_vec()
            }
            Self::P384(byte) => {
                let signature: p384::ecdsa::DerSignature = p384_key(byte).sign(message);
                signature.to_vec()
            }
        }
    }
}

fn p256_key(byte: u8) -> p256::ecdsa::SigningKey {
    p256::ecdsa::SigningKey::from_slice(&[byte; 32]).unwrap()
}

fn p384_key(byte: u8) -> p384::ecdsa::SigningKey {
    p384::ecdsa::SigningKey::from_slice(&[byte; 48]).unwrap()
}

/// Trusts this root and [`APP`], and uses the built-in list of revoked keys.
pub fn trust(root: &x509_cert::Certificate) -> Trust<'_> {
    Trust {
        root,
        revoked_keys: RevokedKeys::built_in(),
        accepted_apps: &[APP],
    }
}

/// Parses each certificate of a chain.
#[cfg(test)]
pub fn parse(chain: &[Vec<u8>]) -> Vec<ChainCertificate<'_>> {
    let certificates = chain.iter().map(|der| ChainCertificate::from_der(der));
    certificates.collect::<Result<_, _>>().unwrap()
}

pub fn extension<T: AssociatedOid + Encode>(critical: bool, value: &T) -> Extension {
    let extn_value = OctetString::new(value.to_der().unwrap()).unwrap();
    Extension {
        extn_id: T::OID,
        critical,
        extn_value,
    }
}

pub fn usage(usage: impl Into<FlagSet<KeyUsages>>) -> Extension {
    extension(true, &KeyUsage(usage.into()))
}

pub fn constraints(ca: bool, path_len_constraint: Option<u8>) -> Extension {
    extension(
        true,
        &BasicConstraints {
            ca,
            path_len_constraint,
        },
    )
}

pub fn attestation(description: &KeyDescription) -> Extension {
    extension(false, description)
}

/// Returns an attestation that obeys all rules.
pub fn key_description() -> KeyDescription {
    KeyDescription {
        attestation_version: 200,
        attestation_security_level: SecurityLevel::TrustedEnvironment,
        keymint_version: 200,
        keymint_security_level: SecurityLevel::TrustedEnvironment,
        challenge: octets(b"updraft-igc-1"),
        unique_id: octets(b""),
        software_enforced: application_id(&[(APP.package, 5)], &[APP_SHA256]),
        hardware_enforced: vec![
            tagged(702, &0u8),
            tagged(704, &root_of_trust()),
            tagged(706, &202_611u32),
        ],
    }
}

pub fn root_of_trust() -> RootOfTrust {
    RootOfTrust {
        verified_boot_key: octets(&[1; 32]),
        device_locked: true,
        verified_boot_state: BootState::Verified,
        verified_boot_hash: Some(octets(&[2; 32])),
    }
}

/// Returns the list that Android supplies for apps with these packages and version codes.
pub fn application_id(packages: &[(&str, i64)], certificates: &[[u8; 32]]) -> AuthorizationList {
    let packages = packages.iter().map(|(name, version_code)| Package {
        name: octets(name.as_bytes()),
        version_code: *version_code,
    });
    let certificates = certificates.iter().map(|sha256| octets(sha256));
    let id = ApplicationId {
        packages: SetOfVec::from_iter(packages).unwrap(),
        certificate_sha256: SetOfVec::from_iter(certificates).unwrap(),
    };
    vec![tagged(709, &octets(&id.to_der().unwrap()))]
}

/// Returns a value with an explicit tag.
pub fn tagged(number: u32, value: &impl Encode) -> Any {
    let tag = Tag::ContextSpecific {
        constructed: true,
        number: TagNumber(number),
    };
    Any::new(tag, value.to_der().unwrap()).unwrap()
}

pub fn octets(bytes: &[u8]) -> OctetString {
    OctetString::new(bytes).unwrap()
}
