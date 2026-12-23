//! The keys in the Android Keystore.

use super::{Keystore, Signing};
use crate::connectivity::NetworkState;
use anyhow::Context as _;
use base64::prelude::*;
use tauri::{AppHandle, Runtime};
use tauri_plugin_updraft::UpdraftMobileExt as _;
use tokio::sync::watch;
use updraft_core::IgcKeyId;
#[cfg(not(debug_assertions))]
use updraft_igc_signature::ACCEPTED_APPS as APPS;
#[cfg(debug_assertions)]
use updraft_igc_signature::DEBUG_APPS as APPS;
use updraft_igc_signature::{KEY_CHALLENGE, RevokedKeys, verify, verify_key};

impl Signing {
    /// Uses the keys of this phone, with the rules that the verifier has for this build of the app.
    pub fn on_phone<R: Runtime>(app: AppHandle<R>, network: watch::Receiver<NetworkState>) -> Self {
        Self {
            keystore: Box::new(PhoneKeystore(app)),
            check_key: |certificates, time| {
                verify_key(certificates, time, RevokedKeys::built_in(), APPS)
            },
            check_file: |file| verify(file, RevokedKeys::built_in(), APPS),
            network,
        }
    }
}

struct PhoneKeystore<R: Runtime>(AppHandle<R>);

/// The start of the names of the keys in the keystore of the app. A library can store other keys there.
const ALIAS_PREFIX: &str = "igc-log-";

fn alias(id: &IgcKeyId) -> String {
    format!("{ALIAS_PREFIX}{}", id.as_str())
}

impl<R: Runtime> Keystore for PhoneKeystore<R> {
    fn create(&self, id: &IgcKeyId) -> anyhow::Result<()> {
        let mobile = self.0.updraft_mobile();
        Ok(mobile.create_signing_key(&alias(id), KEY_CHALLENGE)?)
    }

    fn certificates(&self, id: &IgcKeyId) -> anyhow::Result<Option<Vec<Vec<u8>>>> {
        let mobile = self.0.updraft_mobile();
        let Some(mut certificates) = mobile.signing_key_certificates(&alias(id))? else {
            return Ok(None);
        };
        // The verifier has the root, so the files do not contain it.
        certificates.pop();
        let certificates = certificates.iter().map(|it| BASE64_STANDARD.decode(it));
        let certificates = certificates.collect::<Result<_, _>>();
        certificates
            .map(Some)
            .context("a certificate is not Base64")
    }

    fn sign(&self, id: &IgcKeyId, message: &str) -> anyhow::Result<Option<Vec<u8>>> {
        let signature = self.0.updraft_mobile().sign(&alias(id), message)?;
        let signature = signature.map(|it| BASE64_STANDARD.decode(it)).transpose();
        signature.context("the signature is not Base64")
    }

    fn ids(&self) -> anyhow::Result<Vec<IgcKeyId>> {
        let aliases = self.0.updraft_mobile().signing_key_aliases()?;
        let ids = aliases
            .iter()
            .filter_map(|it| it.strip_prefix(ALIAS_PREFIX));
        Ok(ids.filter_map(|id| id.try_into().ok()).collect())
    }

    fn delete(&self, id: &IgcKeyId) -> anyhow::Result<()> {
        Ok(self.0.updraft_mobile().delete_signing_key(&alias(id))?)
    }
}
