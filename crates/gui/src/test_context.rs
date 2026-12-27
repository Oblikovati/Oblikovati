// SPDX-License-Identifier: GPL-2.0-only
//! Guard context creation in tests that instantiate Dear ImGui directly.
use std::ops::{Deref, DerefMut};

pub(crate) use crate::context_lease::{ContextLease as TestContextLease, acquire};

/// An ImGui context that keeps its test lease until after the context is dropped.
pub struct TestContext {
    context: imgui::Context,
    _lease: TestContextLease,
}

/// Create one guarded test context; example: `let context = test_context::create()`.
pub fn create() -> TestContext {
    let lease = acquire();
    let mut context = imgui::Context::create();
    // Dear ImGui writes imgui.ini into the source tree by default; one got into git (#4432).
    context.set_ini_filename(None);
    TestContext {
        context,
        _lease: lease,
    }
}
impl Deref for TestContext {
    type Target = imgui::Context;
    fn deref(&self) -> &Self::Target {
        &self.context
    }
}
impl DerefMut for TestContext {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.context
    }
}
