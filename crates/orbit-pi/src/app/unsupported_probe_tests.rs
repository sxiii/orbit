//! A catalog probe against a pi that does not implement it is an absent
//! feature, not a failure: the banner stays down and the catalog fallbacks
//! (per-model thinking levels, the bundled command list) cover the gap.
//! Real errors on the same commands still raise the banner.

use super::*;
use crate::theme::{Theme, ThemeId};

fn test_app(cx: &mut gpui::TestAppContext) -> Entity<OrbitApp> {
    cx.update(|cx| {
        cx.set_global(Theme::for_id(ThemeId::Orbit));
        cx.new(OrbitApp::new)
    })
}

/// The reported case: an old pi answers `Unknown command` to the thinking
/// levels probe, and the red banner made a working app look broken.
#[gpui::test]
fn an_unknown_catalog_probe_raises_no_banner(cx: &mut gpui::TestAppContext) {
    let app = test_app(cx);
    cx.update(|cx| {
        app.update(cx, |app, cx| {
            app.on_command_failure(
                "get_available_thinking_levels",
                Some("Unknown command: get_available_thinking_levels"),
                cx,
            );
            assert!(
                app.error.is_none(),
                "an absent feature must not read as a failure, got {:?}",
                app.error
            );
        });
    });
}

/// The suppression is narrow on two axes: only the three catalog probes, and
/// only an unknown/unsupported answer. A genuine probe failure still raises.
#[gpui::test]
fn a_real_probe_failure_still_raises(cx: &mut gpui::TestAppContext) {
    let app = test_app(cx);
    cx.update(|cx| {
        app.update(cx, |app, cx| {
            app.on_command_failure(
                "get_available_thinking_levels",
                Some("connection reset by peer"),
                cx,
            );
            assert!(
                app.error.is_some(),
                "a probe that failed for a real reason must keep its banner"
            );

            app.clear_error_from("get_available_thinking_levels");
            app.on_command_failure("set_model", Some("Unknown command: set_model"), cx);
            assert!(
                app.error.is_some(),
                "an unknown *action* command is a real failure, probe or not"
            );
        });
    });
}