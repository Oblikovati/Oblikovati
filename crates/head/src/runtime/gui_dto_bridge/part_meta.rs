// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for Part Design Views, Model States, and iPart Factory GUI DTOs (#4308).

use oblikovati_api::contract::PartDesignView as _;
use oblikovati_gui::declarative::view_models::{
    ipart::{
        GuiIpartColumn, GuiIpartColumnKind, GuiIpartEditScope, GuiIpartFactory, GuiIpartMember,
        GuiIpartNamingOptions,
    },
    part_views::{
        GuiModelStateEditScope, GuiModelStateMember, GuiModelStateMembers, GuiPartDesignView,
        GuiPartDesignViews,
    },
};
use oblikovati_model::{
    ipart_factory::{
        IpartColumn, IpartColumnKind, IpartEditScope, IpartFactory, IpartMember, IpartNamingOptions,
    },
    model_state::{ModelStateEditScope, ModelStateMembers},
    part_design_view::PartDesignViews,
};
use std::collections::BTreeMap;

pub(crate) fn part_design_views_to_gui(views: &PartDesignViews) -> GuiPartDesignViews {
    GuiPartDesignViews {
        views: views
            .list()
            .iter()
            .map(|view| GuiPartDesignView {
                id: view.id(),
                name: view.name(),
                built_in: view.built_in(),
                active: view.active(),
                locked: view.locked(),
                published: view.published(),
                autosave_camera: view.autosave_camera(),
                annotation_scale: view.annotation_scale(),
                standard_orientation: view.standard_orientation(),
                camera: view.camera().cloned(),
            })
            .collect(),
    }
}

pub(crate) fn model_states_to_gui(states: &ModelStateMembers) -> GuiModelStateMembers {
    let mut suppression_overrides = BTreeMap::new();
    for (&member_id, features) in states.suppression_table() {
        for (&feature_id, &suppressed) in features {
            suppression_overrides.insert((member_id, feature_id), suppressed);
        }
    }
    GuiModelStateMembers {
        members: states
            .list()
            .iter()
            .map(|m| GuiModelStateMember {
                id: m.id,
                name: m.name.clone(),
                primary: m.id == 1,
            })
            .collect(),
        active_id: states.active().map_or(1, |m| m.id),
        edit_scope: match states.edit_scope() {
            ModelStateEditScope::SingleMember => GuiModelStateEditScope::ActiveMember,
            ModelStateEditScope::AllMembers => GuiModelStateEditScope::AllMembers,
        },
        suppression_overrides,
    }
}

pub(crate) fn ipart_edit_scope_to_gui(scope: IpartEditScope) -> GuiIpartEditScope {
    match scope {
        IpartEditScope::Factory => GuiIpartEditScope::Factory,
        IpartEditScope::Member => GuiIpartEditScope::Member,
    }
}

pub(crate) fn ipart_edit_scope_from_gui(scope: GuiIpartEditScope) -> IpartEditScope {
    match scope {
        GuiIpartEditScope::Factory => IpartEditScope::Factory,
        GuiIpartEditScope::Member => IpartEditScope::Member,
    }
}

fn ipart_naming_to_gui(n: &IpartNamingOptions) -> GuiIpartNamingOptions {
    GuiIpartNamingOptions {
        part_number_prefix: n.part_number_prefix.clone(),
        part_number_separator: n.part_number_separator.clone(),
        part_number_start: n.part_number_start,
        part_number_increment: n.part_number_increment,
        part_number_digits: n.part_number_digits,
        member_name_prefix: n.member_name_prefix.clone(),
        member_name_separator: n.member_name_separator.clone(),
        member_name_start: n.member_name_start,
        member_name_increment: n.member_name_increment,
        member_name_digits: n.member_name_digits,
    }
}

fn ipart_naming_from_gui(n: GuiIpartNamingOptions) -> IpartNamingOptions {
    IpartNamingOptions {
        part_number_prefix: n.part_number_prefix,
        part_number_separator: n.part_number_separator,
        part_number_start: n.part_number_start,
        part_number_increment: n.part_number_increment,
        part_number_digits: n.part_number_digits,
        member_name_prefix: n.member_name_prefix,
        member_name_separator: n.member_name_separator,
        member_name_start: n.member_name_start,
        member_name_increment: n.member_name_increment,
        member_name_digits: n.member_name_digits,
    }
}

pub(crate) fn ipart_factory_to_gui(f: &IpartFactory) -> GuiIpartFactory {
    GuiIpartFactory {
        columns: f
            .columns
            .iter()
            .map(|c| GuiIpartColumn {
                id: c.id.clone(),
                header: c.header.clone(),
                kind: match &c.kind {
                    IpartColumnKind::Parameter { parameter_id } => GuiIpartColumnKind::Parameter {
                        parameter_id: *parameter_id,
                    },
                    IpartColumnKind::Suppression { feature_id } => {
                        GuiIpartColumnKind::Suppression {
                            feature_id: *feature_id,
                        }
                    }
                    IpartColumnKind::Property { set, name } => GuiIpartColumnKind::Property {
                        set: set.clone(),
                        name: name.clone(),
                    },
                    IpartColumnKind::Other { default_value } => GuiIpartColumnKind::Other {
                        default_value: default_value.clone(),
                    },
                },
            })
            .collect(),
        members: f
            .members
            .iter()
            .map(|m| GuiIpartMember {
                id: m.id,
                member_name: m.member_name.clone(),
                part_number: m.part_number.clone(),
                values: m.values.clone(),
            })
            .collect(),
        active_member: f.active_member,
        next_member_id: f.next_member_id,
        next_other_index: f.next_other_index,
        naming: ipart_naming_to_gui(&f.naming),
        edit_scope: ipart_edit_scope_to_gui(f.edit_scope),
    }
}

pub(crate) fn ipart_factory_from_gui(f: GuiIpartFactory) -> IpartFactory {
    IpartFactory {
        columns: f
            .columns
            .into_iter()
            .map(|c| IpartColumn {
                id: c.id,
                header: c.header,
                kind: match c.kind {
                    GuiIpartColumnKind::Parameter { parameter_id } => {
                        IpartColumnKind::Parameter { parameter_id }
                    }
                    GuiIpartColumnKind::Suppression { feature_id } => {
                        IpartColumnKind::Suppression { feature_id }
                    }
                    GuiIpartColumnKind::Property { set, name } => {
                        IpartColumnKind::Property { set, name }
                    }
                    GuiIpartColumnKind::Other { default_value } => {
                        IpartColumnKind::Other { default_value }
                    }
                },
            })
            .collect(),
        members: f
            .members
            .into_iter()
            .map(|m| IpartMember {
                id: m.id,
                member_name: m.member_name,
                part_number: m.part_number,
                values: m.values,
            })
            .collect(),
        active_member: f.active_member,
        next_member_id: f.next_member_id,
        next_other_index: f.next_other_index,
        naming: ipart_naming_from_gui(f.naming),
        edit_scope: ipart_edit_scope_from_gui(f.edit_scope),
    }
}
