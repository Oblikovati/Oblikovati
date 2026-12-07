// SPDX-License-Identifier: GPL-2.0-only
//! Frozen white-box legacy BDD strangler crate (#4298).
//!
//! All new and migrated BDD step definitions must be added to `crates/bdd` (`oblikovati-bdd`).
//! `xtask archguard` enforces a non-increasing file and step-binding ceiling on this crate
//! until every area is migrated and `crates/bdd-legacy` + `DesktopOwner` are deleted (#4298).
