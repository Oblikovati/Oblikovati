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

fn owner() -> DummyOwner {
    DummyOwner(Arc::new(AtomicU64::new(1)))
}

#[test]
fn a_scope_is_current_until_its_owner_moves_to_the_next_generation() {
    let owner = owner();
    let first = owner.evaluation_scope();
    assert_eq!(first.generation(), 1);
    assert!(first.is_current(&owner) && !first.is_superseded());
    owner.0.fetch_add(1, Ordering::AcqRel);
    assert!(first.is_superseded() && !first.is_current(&owner));
    assert!(first.belongs_to(&owner), "the owner is the same");
    assert!(!first.same_scope(&owner.evaluation_scope()));
}

#[test]
fn a_scope_of_another_or_a_closed_owner_is_not_current() {
    let (first, second) = (owner(), owner());
    let scope = first.evaluation_scope();
    assert!(!scope.belongs_to(&second) && !scope.is_current(&second));
    assert!(!scope.same_scope(&second.evaluation_scope()));
    drop(first);
    assert!(scope.is_superseded(), "a scope does not keep its owner");
}
