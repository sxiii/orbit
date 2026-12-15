//! The settings page's Tab ring: back, nav, the section's chips, radio groups
//! and switches — every one of them a stop, none of them skipped. The bug this
//! guards: `.focusable()` without `tab_stop(true)` left the radio groups out
//! of the traversal order, so Tab walked past the page's own controls.
//!
//! The app is the window's root view here (not an element drawn into an empty
//! window): a redraw triggered by `cx.notify()` repaints the root view, and an
//! empty root would leave the traversal map empty after the first Tab.

use super::*;

#[gpui::test]
fn settings_tab_visits_the_page_controls(cx: &mut gpui::TestAppContext) {
    let mut theme = Theme::for_id(crate::theme::ThemeId::Orbit);
    theme.ui.motion = crate::theme::MotionPreference::Reduced;
    cx.update(|cx| {
        cx.set_global(theme);
        cx.set_global(crate::theme::AppearancePrefs::default());
        crate::bind_keys(cx);
    });
    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = OrbitApp::new(cx);
        app.setup_open = false;
        app.layout_restored = true;
        app.settings_open = true;
        app.settings_section = SettingsSection::Appearance;
        app.watch_window_activation(window, cx);
        app
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let back = app.read(cx).settings_back_focus.clone();
        window.focus(&back);
    });
    let nav = app.read_with(cx, |app, _| app.settings_nav_focus.clone());
    let back = app.read_with(cx, |app, _| app.settings_back_focus.clone());

    // First stop after the back button is the search field (a text field is a
    // tab stop now), then the nav list.
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        let search = app.read(cx).settings_search.read(cx).focus_handle(cx);
        assert!(search.is_focused(window), "Tab reaches the search field");
    });
    cx.simulate_keystrokes("tab");
    cx.update(|window, _| {
        assert!(nav.is_focused(window), "Tab reaches the section list");
    });

    // The page's radio groups are on screen and part of the ring.
    let _ = cx.draw(
        point(px(0.), px(0.)),
        gpui::size(px(1470.), px(922.)),
        |_, _| app.clone(),
    );
    assert!(
        cx.debug_bounds("builtin-gradients").is_some(),
        "the Appearance section paints its builtin radio groups"
    );

    // From the nav, the ring must pass through the section's own controls
    // (radio groups, chips, switches) before it wraps back to the back
    // button: a ring of only the two containers would mean the page's
    // controls are still not stops.
    let mut hops = 0;
    loop {
        cx.simulate_keystrokes("tab");
        hops += 1;
        assert!(hops < 40, "the ring never wraps back to the back button");
        let wrapped = cx.update(|window, _| back.is_focused(window));
        if wrapped {
            break;
        }
    }
    assert!(
        hops >= 4,
        "the nav and the back button need the page's controls between them, got {} stops in the ring",
        hops + 2
    );
}

/// The user's exact scenario: Settings → Worktrees → the Default Location
/// field. Tab from inside the field must land in the next field — the caret
/// (the text field's focus signal) has to appear there, not vanish. The bug
/// this guards: a `ComposerInput` whose handle was not a tab stop, so Tab
/// skipped the next field and focus disappeared into a control the user could
/// not see.
#[gpui::test]
fn settings_tab_leaves_a_text_field(cx: &mut gpui::TestAppContext) {
    let mut theme = Theme::for_id(crate::theme::ThemeId::Orbit);
    theme.ui.motion = crate::theme::MotionPreference::Reduced;
    cx.update(|cx| {
        cx.set_global(theme);
        cx.set_global(crate::theme::AppearancePrefs::default());
        crate::bind_keys(cx);
    });
    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = OrbitApp::new(cx);
        app.setup_open = false;
        app.layout_restored = true;
        app.settings_open = true;
        app.settings_section = SettingsSection::Worktrees;
        app.watch_window_activation(window, cx);
        app
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let input = app.read(cx).worktree_dir_input.read(cx).focus_handle(cx);
        window.focus(&input);
    });
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| {
        let dir = app.read(cx).worktree_dir_input.read(cx).focus_handle(cx);
        let script = app.read(cx).worktree_script_input.read(cx).focus_handle(cx);
        assert!(
            !dir.is_focused(window),
            "Tab leaves the focused Default Location field"
        );
        assert!(
            script.is_focused(window),
            "Tab lands in the next field (the Setup script field), so its caret appears"
        );
    });
}