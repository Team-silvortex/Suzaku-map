//! Separate slots for explicit assistant messages and keyboard predictions.
//! A delayed worker can claim only its original live ticket, exactly once.
use std::sync::Mutex;

struct Ticket<T> {
    id: i64,
    claimed: bool,
    cancellation: T,
}

pub(super) struct Slot<T>(Mutex<Option<Ticket<T>>>);

impl<T: Clone> Slot<T> {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub(super) fn start(&self, id: i64, cancellation: T) -> bool {
        let Ok(mut slot) = self.0.lock() else {
            return false;
        };
        if id <= 0 || slot.is_some() {
            return false;
        }
        *slot = Some(Ticket {
            id,
            claimed: false,
            cancellation,
        });
        true
    }

    pub(super) fn claim(&self, id: i64) -> Option<T> {
        let mut slot = self.0.lock().ok()?;
        let ticket = slot.as_mut().filter(|t| t.id == id && !t.claimed)?;
        ticket.claimed = true;
        Some(ticket.cancellation.clone())
    }

    pub(super) fn take(&self, id: i64) -> Option<T> {
        self.0
            .lock()
            .ok()?
            .take_if(|t| t.id == id)
            .map(|t| t.cancellation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prediction::PredictionCancellation;

    #[test]
    fn late_worker_cannot_claim_or_retire_a_new_keyboard_call() {
        let slot = Slot::new();
        assert!(!slot.start(0, PredictionCancellation::default()));
        assert!(slot.start(1, PredictionCancellation::default()));
        assert!(!slot.start(2, PredictionCancellation::default()));
        slot.take(1).unwrap().cancel();
        assert!(slot.start(2, PredictionCancellation::default()));
        assert!(slot.claim(1).is_none());
        assert!(slot.take(1).is_none());
        let live = slot.claim(2).unwrap();
        assert!(slot.claim(2).is_none());
        assert!(!live.is_cancelled());
        slot.take(2).unwrap().cancel();
        assert!(live.is_cancelled());
    }
}
