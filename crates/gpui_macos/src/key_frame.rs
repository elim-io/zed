//! Whether a window's key change draws its frame at once (Ensemble ADR-0214). No platform call is made here.
//!
//! Its tests need no macOS: `rustc --test --edition 2024 crates/gpui_macos/src/key_frame.rs`.

/// A window that becomes key (`windowDidBecomeKey:` and the window is key) draws its frame synchronously, on its
/// first activation as on every later one; a resign, or a spurious become-key of a window that is not key, does not.
pub(crate) fn draws_now(becomes_key: bool, is_key: bool) -> bool {
    becomes_key && is_key
}

#[cfg(test)]
mod tests {
    use super::draws_now;

    /// The first show of a window made hidden (a kept panel) is its first activation: it draws at once, as the
    /// second does (upstream's `activated_least_once` drew only from the second).
    #[test]
    fn the_first_activation_draws_at_once_as_every_later_one() {
        for _activation in 0..3 {
            assert!(draws_now(true, true));
        }
    }

    #[test]
    fn a_resign_or_a_spurious_become_key_draws_nothing() {
        assert!(!draws_now(false, false));
        assert!(!draws_now(false, true));
        assert!(!draws_now(true, false));
    }
}
