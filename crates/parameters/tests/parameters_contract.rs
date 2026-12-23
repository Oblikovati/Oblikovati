// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract test suite for `oblikovati-parameters` (parallel execution via `autotests = true`).
#![allow(unused_crate_dependencies)]

#[path = "parameters_contract/context_derived_settings_contract.rs"]
mod context_derived_settings_contract;
#[path = "parameters_contract/expression.rs"]
mod expression;
#[path = "parameters_contract/expression_binding.rs"]
mod expression_binding;
#[path = "parameters_contract/expression_functions.rs"]
mod expression_functions;
#[path = "parameters_contract/expression_oracle.rs"]
mod expression_oracle;
#[path = "parameters_contract/fits.rs"]
mod fits;
#[path = "parameters_contract/parameter.rs"]
mod parameter;
#[path = "parameters_contract/parameter_authored.rs"]
mod parameter_authored;
#[path = "parameters_contract/parameter_batch_expressions.rs"]
mod parameter_batch_expressions;
#[path = "parameters_contract/parameter_choices.rs"]
mod parameter_choices;
#[path = "parameters_contract/parameter_conversion.rs"]
mod parameter_conversion;
#[path = "parameters_contract/parameter_copy.rs"]
mod parameter_copy;
#[path = "parameters_contract/parameter_derived.rs"]
mod parameter_derived;
#[path = "parameters_contract/parameter_derived_edit.rs"]
mod parameter_derived_edit;
#[path = "parameters_contract/parameter_diagnostics.rs"]
mod parameter_diagnostics;
#[path = "parameters_contract/parameter_editor.rs"]
mod parameter_editor;
#[path = "parameters_contract/parameter_fits.rs"]
mod parameter_fits;
#[path = "parameters_contract/parameter_groups.rs"]
mod parameter_groups;
#[path = "parameters_contract/parameter_literals.rs"]
mod parameter_literals;
#[path = "parameters_contract/parameter_presentation.rs"]
mod parameter_presentation;
#[path = "parameters_contract/parameter_property.rs"]
mod parameter_property;
#[path = "parameters_contract/parameter_reads.rs"]
mod parameter_reads;
#[path = "parameters_contract/parameter_rename.rs"]
mod parameter_rename;
#[path = "parameters_contract/parameter_service.rs"]
mod parameter_service;
#[path = "parameters_contract/parameter_settings.rs"]
mod parameter_settings;
#[path = "parameters_contract/parameter_sweep.rs"]
mod parameter_sweep;
#[path = "parameters_contract/parameter_tolerance.rs"]
mod parameter_tolerance;
#[path = "parameters_contract/parameter_unit_preferences.rs"]
mod parameter_unit_preferences;
#[path = "parameters_contract/property_format.rs"]
mod property_format;
#[path = "parameters_contract/slice_codec_wire_contract.rs"]
mod slice_codec_wire_contract;
#[path = "parameters_contract/wire_service_contract.rs"]
mod wire_service_contract;
