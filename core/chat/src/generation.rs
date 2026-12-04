// SPDX-License-Identifier: AGPL-3.0-only

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Opaque, cloneable identity and cooperative stop signal for one generation.
/// Never reuse a generation for a different request.
#[derive(Clone)]
pub struct Generation {
    id: u64,
    stop: Arc<AtomicBool>,
}

impl Generation {
    pub(crate) fn new(id: u64) -> Self {
        Self {
            id,
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Sequence number within the owning conversation, not a global ID.
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn is_stop_requested(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    pub(crate) fn request_stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.stop, &other.stop)
    }
}
