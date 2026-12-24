//! Decides in which builds the pilot can turn off developer mode.

use tauri::PackageInfo;

/// Returns whether developer mode is always on. This is the case in debug and nightly builds.
#[tauri::command]
pub fn is_developer_mode_always_on<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> bool {
    is_always_on(app.package_info())
}

/// See [`is_developer_mode_always_on()`].
pub fn is_always_on(package: &PackageInfo) -> bool {
    cfg!(debug_assertions) || is_nightly(package)
}

/// Returns whether the package has a version of the nightly workflow, such as
/// `0.0.0-nightly.20261222+76b4eac`.
fn is_nightly(package: &PackageInfo) -> bool {
    package.version.pre.starts_with("nightly.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::invoke;
    use claims::{assert_ok, assert_ok_eq};
    use serde_json::json;

    #[test]
    fn only_the_version_of_the_nightly_workflow_is_a_nightly_build() {
        let context = crate::context::<tauri::test::MockRuntime>();
        let mut package = context.package_info().clone();
        for (version, nightly) in [
            ("0.0.0-nightly.20261222+76b4eac", true),
            ("0.0.0", false),
            ("1.0.0-beta.1", false),
            ("1.0.0+nightly.1", false),
        ] {
            package.version = assert_ok!(version.parse());
            assert_eq!(is_nightly(&package), nightly, "{version}");
        }
    }

    #[test]
    fn the_command_reports_that_a_debug_build_is_always_in_developer_mode() {
        let app = assert_ok!(
            tauri::test::mock_builder()
                .invoke_handler(tauri::generate_handler![is_developer_mode_always_on])
                .build(tauri::test::mock_context(tauri::test::noop_assets()))
        );

        let response = invoke(&app, "is_developer_mode_always_on", json!({}));

        assert_ok_eq!(response, json!(true));
    }
}
