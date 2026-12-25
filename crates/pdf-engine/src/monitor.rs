use std::sync::atomic::{AtomicBool, Ordering};

use crate::{EngineError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Combine,
    Compress,
    /// Rebuilding the file to settle the best quality; the number of attempts is not known.
    Fit,
    Check,
    Draw,
    /// Recognising the text of scans.
    Read,
}

type Listener = Box<dyn Fn(Step, usize, usize) + Send + Sync>;

/// Reports progress of a long job and lets another thread stop it.
pub struct Monitor {
    cancelled: AtomicBool,
    listener: Listener,
}

impl Monitor {
    pub fn new(listener: impl Fn(Step, usize, usize) + Send + Sync + 'static) -> Self {
        Self { cancelled: AtomicBool::new(false), listener: Box::new(listener) }
    }

    pub fn silent() -> Self {
        Self::new(|_, _, _| {})
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(EngineError::Cancelled);
        }
        Ok(())
    }

    pub(crate) fn report(&self, step: Step, done: usize, total: usize) -> Result<()> {
        self.check()?;
        (self.listener)(step, done, total);
        Ok(())
    }
}
