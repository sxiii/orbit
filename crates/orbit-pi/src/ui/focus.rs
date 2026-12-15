//! Focus-visible state: which input modality moved focus last.
//!
//! GPUI 0.2 has no `:focus-visible`, so a focused control cannot tell a
//! keyboard arrival from a pointer one on its own. This module keeps one
//! global bit: Tab traversal (and only it) raises it, a pointer press lowers
//! it. The focus-ring refinements read [`keyboard_active`] at paint time, so
//! the ring paints for keyboard users and never stays behind a mouse click.

use std::sync::atomic::{AtomicBool, Ordering};

static KEYBOARD_FOCUS: AtomicBool = AtomicBool::new(false);

/// Focus arrived by keyboard (Tab traversal): the ring may paint.
pub(crate) fn mark_keyboard() {
    KEYBOARD_FOCUS.store(true, Ordering::Relaxed);
}

/// The pointer moved focus or clicked: the ring must not paint.
pub(crate) fn mark_pointer() {
    KEYBOARD_FOCUS.store(false, Ordering::Relaxed);
}

/// Whether a focused control should draw its focus ring right now.
pub(crate) fn keyboard_active() -> bool {
    KEYBOARD_FOCUS.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_lowers_and_the_keyboard_raises() {
        mark_pointer();
        assert!(!keyboard_active());
        mark_keyboard();
        assert!(keyboard_active());
        mark_pointer();
        assert!(!keyboard_active());
    }
}