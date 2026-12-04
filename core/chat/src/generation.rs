// SPDX-License-Identifier: AGPL-3.0-only

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Default)]
struct Control {
    stop: AtomicBool,
    claimed: AtomicBool,
}

/// Opaque, cloneable identity and cooperative stop signal for one generation.
#[derive(Clone)]
pub struct Generation {
    id: u64,
    control: Arc<Control>,
}

impl Generation {
    pub(crate) fn new(id: u64) -> Self {
        Self {
            id,
            control: Arc::new(Control::default()),
        }
    }

    /// Sequence number within the owning conversation, not a global ID.
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn is_stop_requested(&self) -> bool {
        self.control.stop.load(Ordering::Acquire)
    }

    /// Only one adapter may claim this generation, even across cloned handles.
    /// This does not itself authorize any network operation.
    pub fn try_claim_execution(&self) -> bool {
        !self.is_stop_requested()
            && self
                .control
                .claimed
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            && !self.is_stop_requested()
    }

    pub(crate) fn request_stop(&self) {
        self.control.stop.store(true, Ordering::Release);
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.control, &other.control)
    }
}
