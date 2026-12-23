//! The Windows DLL `IGC-XUP.DLL`, which verifies signed IGC files of Updraft.
//!
//! Programs such as IGC Shell load one DLL for each manufacturer of flight recorders. Section D.3 of
//! the [IGC specification 3.0] defines the 16 functions of such a DLL. A program finds them by their
//! names and calls them with the calling convention `cdecl`. IGC Shell does not load a DLL without
//! all 16 functions.
//!
//! # Build
//!
//! IGC Shell is a 32-bit program, and it can load only a 32-bit DLL. Build the DLL for the target
//! `i686-pc-windows-msvc` with `-C target-feature=+crt-static`, because the specification does not
//! permit a separate C runtime. Then rename `updraft_igc_dll.dll` to `IGC-XUP.DLL`. The DLL needs
//! Windows 10 or later, as all Rust programs for this target.
//!
//! On other platforms, the crate contains the checks, but no function for other programs.
//!
//! [IGC specification 3.0]: https://www.fai.org/sites/default/files/2026-12/IGC%20Specification%20V3.0%20-%202026-12-01.pdf

#[cfg(windows)]
#[expect(unsafe_code, reason = "a DLL for C programs has `unsafe` functions")]
mod api;
pub mod check;
#[cfg(windows)]
#[expect(unsafe_code, reason = "the functions of Windows are `unsafe`")]
mod system;
#[cfg(test)]
mod test_app;
