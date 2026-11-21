use std::sync::atomic::{AtomicBool, Ordering};

// A fixed enable-keyboard setting cannot reflect the service being disconnected by Android.
static SERVICE_OPEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_service_open(open: bool) {
    SERVICE_OPEN.store(open, Ordering::Relaxed);
}

pub(crate) fn keyboard_enabled(configured: bool, server_permission: Option<bool>) -> bool {
    configured && server_permission != Some(false) && SERVICE_OPEN.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessibility_and_keyboard_policy_must_both_allow_remote_input() {
        set_service_open(false);
        assert!(!keyboard_enabled(true, Some(true)));
        set_service_open(true);
        assert!(!keyboard_enabled(false, Some(true)));
        assert!(!keyboard_enabled(true, Some(false)));
        assert!(keyboard_enabled(true, Some(true)));
        assert!(keyboard_enabled(true, None));
        set_service_open(false);
        assert!(!keyboard_enabled(true, None));
    }
}
