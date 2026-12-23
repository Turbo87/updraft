/// An app that can sign files.
///
/// Android identifies an app by its package and its signing certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptedApp {
    pub package: &'static str,
    /// The SHA-256 of the signing certificate in DER form. `None` accepts each certificate, so anyone can
    /// sign such an app.
    pub certificate_sha256: Option<[u8; 32]>,
    /// The version code of the oldest accepted version.
    pub minimum_version_code: i64,
}

/// The official Updraft apps.
///
/// An accepted version must not be debuggable, because a debugger can change the data before the
/// signature.
pub const ACCEPTED_APPS: &[AcceptedApp] = &[
    // The version code is the UTC date of the build. Builds from before 2026-12-23 can come from other
    // branches than `main`.
    AcceptedApp {
        package: "aero.updraft.nightly",
        certificate_sha256: Some([
            0x97, 0xfc, 0xd2, 0x4b, 0x9c, 0xab, 0xe0, 0xc2, 0x15, 0x0a, 0x97, 0x5b, 0xe8, 0xe0,
            0x3c, 0x8b, 0x5a, 0xd9, 0x51, 0x42, 0x69, 0x63, 0x76, 0xbe, 0xc1, 0x68, 0xe8, 0xf5,
            0x1a, 0x25, 0xa4, 0xf5,
        ]),
        minimum_version_code: 20_261_224,
    },
];

/// The debug build of the app, with the signing certificate of any developer.
///
/// A developer can then test the signature on a phone. Use this only in the app and never in a
/// verifier. It exists only in debug builds, so a release build that uses it does not compile.
#[cfg(debug_assertions)]
pub const DEBUG_APPS: &[AcceptedApp] = &[AcceptedApp {
    package: "aero.updraft.debug",
    certificate_sha256: None,
    minimum_version_code: 1,
}];
