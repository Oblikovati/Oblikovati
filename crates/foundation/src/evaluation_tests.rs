// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

struct DummyOwner(Arc<AtomicU64>);

impl HasEvaluationScope for DummyOwner {
    fn evaluation_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.0, self.0.load(Ordering::Acquire))
    }
}

struct DummyCandidate {
    seal: PreparedCandidateSeal,
    source: EvaluationScope,
}

impl SealedCandidate for DummyCandidate {
    fn candidate_seal(&self) -> PreparedCandidateSeal {
        self.seal.clone()
    }

    fn candidate_source_scope(&self) -> EvaluationScope {
        self.source.clone()
    }
}

#[test]
fn scope_and_transition_verify_owner_and_generation() {
    let owner = DummyOwner(Arc::new(AtomicU64::new(1)));
    let s1 = owner.evaluation_scope();
    assert_eq!(s1.generation(), 1);
    assert!(s1.is_current(&owner));
    assert!(!s1.is_superseded());

    let candidate = DummyCandidate {
        seal: PreparedCandidateSeal::new(),
        source: s1.clone(),
    };
    let prepared = PreparedValue::new(&candidate, 42u32);
    prepared.validate(&candidate).unwrap();
    prepared
        .validate_target(&candidate.candidate_source_scope())
        .unwrap();
    owner.0.fetch_add(1, Ordering::AcqRel);
    let transition = EvaluationTransition::new(s1.clone(), owner.evaluation_scope());
    let token = PublicationToken::for_scope(transition.target_scope());
    let val = prepared.install(&token);
    assert_eq!(val, 42);
    assert_eq!(transition.target_generation(), 2);
    assert!(transition.matches(&s1, &owner));
    assert!(s1.is_superseded());
}
