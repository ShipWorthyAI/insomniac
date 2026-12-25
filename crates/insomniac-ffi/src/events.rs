//! Queue between the engine's worker thread and the app's main thread.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use insomniac_core::engine::{EngineEvent, EventSink};

/// Tells the app that [`EventQueue::pop`] has something to return.
///
/// Called on whichever thread queued the event, so it must be safe to call from any thread and
/// must not block.
pub type WakeFn = extern "C" fn();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    Blinked,
    DryRun,
    Error(String),
    Stopped,
    /// A Rust thread panicked. Not tied to an engine, so its generation is 0.
    Panicked(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub generation: u64,
    pub kind: EventKind,
}

#[derive(Default)]
pub struct EventQueue {
    events: Mutex<VecDeque<Event>>,
    wake: Mutex<Option<WakeFn>>,
}

impl EventQueue {
    pub fn set_wake(&self, wake: Option<WakeFn>) {
        *self.wake.lock().unwrap_or_else(PoisonError::into_inner) = wake;
    }

    pub fn push(&self, event: Event) {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(event);
        // Copied out first so that no lock is held while the app's code runs.
        let wake = *self.wake.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(wake) = wake {
            wake();
        }
    }

    pub fn pop(&self) -> Option<Event> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// Tags everything one engine reports with the generation the app gave that engine.
pub struct QueueSink {
    pub generation: u64,
    pub events: Arc<EventQueue>,
}

impl EventSink for QueueSink {
    fn on_event(&mut self, event: EngineEvent) {
        let kind = match event {
            EngineEvent::Blinked(_) => EventKind::Blinked,
            EngineEvent::DryRun(_) => EventKind::DryRun,
            EngineEvent::Error(message) => EventKind::Error(message),
            EngineEvent::Stopped => EventKind::Stopped,
        };
        self.events.push(Event {
            generation: self.generation,
            kind,
        });
    }
}
