// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked evaluation scopes.

use std::sync::{
    Arc, Weak,
    atomic::{AtomicU64, Ordering},
};

/// Any document history owner that issues weak generation-checked evaluation scopes.
pub trait HasEvaluationScope {
    /// Capture the current generation proof without keeping a closed owner alive.
    fn evaluation_scope(&self) -> EvaluationScope;
}

/// Read-only ownership and generation proof. A weak reference cannot keep a closed owner alive.
#[derive(Clone, Debug)]
pub struct EvaluationScope {
    owner: Weak<AtomicU64>,
    generation: u64,
}

impl EvaluationScope {
    /// Bind a new scope to an owner generation counter at its current generation.
    pub fn new(owner: &Arc<AtomicU64>, generation: u64) -> Self {
        Self {
            owner: Arc::downgrade(owner),
            generation,
        }
    }

    /// Inspect the captured generation.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Poll cancellation without borrowing the owner.
    pub fn is_superseded(&self) -> bool {
        self.owner
            .upgrade()
            .is_none_or(|owner| owner.load(Ordering::Acquire) != self.generation)
    }

    /// Prove both owner identity and current generation.
    pub fn is_current<H: HasEvaluationScope + ?Sized>(&self, owner: &H) -> bool {
        self.belongs_to(owner) && !self.is_superseded()
    }

    /// Compare two scopes for exact owner and generation identity.
    pub fn same_scope(&self, other: &Self) -> bool {
        self.owner.ptr_eq(&other.owner) && self.generation == other.generation
    }

    /// Prove owner identity independently of freshness.
    pub fn belongs_to<H: HasEvaluationScope + ?Sized>(&self, owner: &H) -> bool {
        self.owner.ptr_eq(&owner.evaluation_scope().owner)
    }
}

impl HasEvaluationScope for EvaluationScope {
    fn evaluation_scope(&self) -> EvaluationScope {
        self.clone()
    }
}

#[cfg(test)]
#[path = "evaluation_tests.rs"]
mod tests;
