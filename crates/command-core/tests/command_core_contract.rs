// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 black-box contract tests for `oblikovati-command-core` (#4266 / ADR-0048).
#![allow(unused_crate_dependencies)]

#[path = "command_core_contract/catalog_contract.rs"]
mod catalog_contract;
#[path = "command_core_contract/mock_tool.rs"]
mod mock_tool;
#[path = "command_core_contract/preset_contract.rs"]
mod preset_contract;
#[path = "command_core_contract/repl_contract.rs"]
mod repl_contract;
#[path = "command_core_contract/router_contract.rs"]
mod router_contract;
