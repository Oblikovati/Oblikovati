// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked evaluation scopes and atomic prepared publications.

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

/// Proof of one accepted edit, without claiming that any geometry is reusable.
pub struct EvaluationTransition {
    source: EvaluationScope,
    target: EvaluationScope,
}

impl EvaluationTransition {
    /// Construct a transition from the accepted source and target scopes.
    pub fn new(source: EvaluationScope, target: EvaluationScope) -> Self {
        Self { source, target }
    }

    /// Verify the exact source generation and current target owner.
    pub fn matches<H: HasEvaluationScope + ?Sized>(
        &self,
        source: &EvaluationScope,
        owner: &H,
    ) -> bool {
        self.source.same_scope(source)
            && self.target.is_current(owner)
            && self.source.belongs_to(owner)
    }

    /// Borrow a clone of the accepted target scope.
    pub fn target_scope(&self) -> EvaluationScope {
        self.target.clone()
    }

    /// Read the accepted target generation.
    pub fn target_generation(&self) -> u64 {
        self.target.generation
    }
}

/// Identifies one private candidate, including one later abandoned.
#[derive(Clone, Debug)]
pub struct PreparedCandidateSeal(Arc<()>);

impl PreparedCandidateSeal {
    /// Mint a fresh candidate seal.
    pub fn new() -> Self {
        Self(Arc::new(()))
    }

    /// Check whether this seal matches the given candidate.
    pub fn matches<C: SealedCandidate + ?Sized>(&self, candidate: &C) -> bool {
        Arc::ptr_eq(&self.0, &candidate.candidate_seal().0)
    }
}

impl Default for PreparedCandidateSeal {
    fn default() -> Self {
        Self::new()
    }
}

/// Any private candidate edit or dependent refresh carrying a candidate seal and source scope.
pub trait SealedCandidate {
    /// Return the seal identifying the originating private edit.
    fn candidate_seal(&self) -> PreparedCandidateSeal;

    /// Return the unchanged source scope for validation prior to publication.
    fn candidate_source_scope(&self) -> EvaluationScope;
}

/// An unforgeable publication capability passed only after source history accepts an edit.
#[doc(hidden)]
pub struct PublicationToken(EvaluationScope);

impl PublicationToken {
    /// Construct a token for a freshly published target scope.
    #[doc(hidden)]
    pub fn for_scope(scope: EvaluationScope) -> Self {
        Self(scope)
    }

    /// Extract the published target scope.
    pub fn scope(&self) -> EvaluationScope {
        self.0.clone()
    }
}

/// A source-checked part of one prepared publication.
pub trait PreparedPublication {
    /// The installed value returned after all components publish.
    type Output;

    /// Check the private candidate without changing any owner.
    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String>;

    /// Confirm that name bindings target the owning document history.
    fn validate_target(&self, _source: &EvaluationScope) -> Result<(), String> {
        Ok(())
    }

    /// Install a checked component using an unforgeable publication token.
    #[doc(hidden)]
    fn install(self, token: &PublicationToken) -> Self::Output;
}

impl<A: PreparedPublication, B: PreparedPublication> PreparedPublication for (A, B) {
    type Output = (A::Output, B::Output);

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        self.0.validate(candidate)?;
        self.1.validate(candidate)
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        self.0.validate_target(source)?;
        self.1.validate_target(source)
    }

    fn install(self, token: &PublicationToken) -> Self::Output {
        (self.0.install(token), self.1.install(token))
    }
}

impl<P: PreparedPublication> PreparedPublication for Vec<P> {
    type Output = Vec<P::Output>;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        for part in self {
            part.validate(candidate)?;
        }
        Ok(())
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        for part in self {
            part.validate_target(source)?;
        }
        Ok(())
    }

    fn install(self, token: &PublicationToken) -> Self::Output {
        self.into_iter().map(|part| part.install(token)).collect()
    }
}

impl<P: PreparedPublication> PreparedPublication for Option<P> {
    type Output = Option<P::Output>;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        match self {
            Some(part) => part.validate(candidate),
            None => Ok(()),
        }
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        match self {
            Some(part) => part.validate_target(source),
            None => Ok(()),
        }
    }

    fn install(self, token: &PublicationToken) -> Self::Output {
        self.map(|part| part.install(token))
    }
}

impl PreparedPublication for () {
    type Output = ();

    fn validate(&self, _: &dyn SealedCandidate) -> Result<(), String> {
        Ok(())
    }

    fn install(self, _: &PublicationToken) -> Self::Output {}
}

/// A value captured for one exact private candidate.
pub struct PreparedValue<T> {
    seal: PreparedCandidateSeal,
    value: T,
}

impl<T> PreparedValue<T> {
    /// Seal a value to its candidate.
    pub fn new<C: SealedCandidate + ?Sized>(candidate: &C, value: T) -> Self {
        Self {
            seal: candidate.candidate_seal(),
            value,
        }
    }
}

impl<T> PreparedPublication for PreparedValue<T> {
    type Output = T;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        if !self.seal.matches(candidate) {
            return Err("prepared value: expected its exact private candidate".into());
        }
        Ok(())
    }

    fn install(self, _: &PublicationToken) -> T {
        self.value
    }
}

/// Select one prepared result without losing its concrete publication type.
pub enum PreparedChoice<A, B> {
    First(A),
    Second(B),
}

impl<A: PreparedPublication, B: PreparedPublication> PreparedPublication for PreparedChoice<A, B> {
    type Output = PreparedChoice<A::Output, B::Output>;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        match self {
            Self::First(value) => value.validate(candidate),
            Self::Second(value) => value.validate(candidate),
        }
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        match self {
            Self::First(value) => value.validate_target(source),
            Self::Second(value) => value.validate_target(source),
        }
    }

    fn install(self, token: &PublicationToken) -> Self::Output {
        match self {
            Self::First(value) => PreparedChoice::First(value.install(token)),
            Self::Second(value) => PreparedChoice::Second(value.install(token)),
        }
    }
}

/// Assemble already validated publication parts without further fallible work.
pub struct PreparedMapped<P, F> {
    parts: P,
    assemble: F,
}

impl<P, F> PreparedMapped<P, F> {
    /// Retain the parts and their infallible assembly function.
    pub fn new(parts: P, assemble: F) -> Self {
        Self { parts, assemble }
    }
}

impl<P: PreparedPublication, F, U> PreparedPublication for PreparedMapped<P, F>
where
    F: FnOnce(P::Output, EvaluationScope) -> U,
{
    type Output = U;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        self.parts.validate(candidate)
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        self.parts.validate_target(source)
    }

    fn install(self, token: &PublicationToken) -> U {
        (self.assemble)(self.parts.install(token), token.scope())
    }
}

#[cfg(test)]
#[path = "evaluation_tests.rs"]
mod tests;
