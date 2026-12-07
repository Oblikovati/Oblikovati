// SPDX-License-Identifier: GPL-2.0-only
//! Feature-gated (`test-support`) native add-in fixture compiler for integration tests.

pub mod compiler;
pub mod isolation;
pub mod resources;

pub use compiler::WorkflowCompiler;
pub use resources::{FixtureResources, run};
