// SPDX-License-Identifier: GPL-2.0-only
//! Category tabs (Parameters, Properties, Suppression, Other) for iPart Author.
use super::IpartTab;
use crate::GuiModelBrowser;
use crate::declarative::view_models::ipart::{
    GuiIpartColumnKind as IpartColumnKind, GuiIpartFactory as IpartFactory,
};
use imgui::Ui;
use oblikovati_foundation::{DESIGN_TRACKING, SUMMARY_INFORMATION};
use std::collections::BTreeMap;

const STANDARD_PROPERTIES: &[(&str, &str)] = &[
    (SUMMARY_INFORMATION, "Title"),
    (SUMMARY_INFORMATION, "Subject"),
    (SUMMARY_INFORMATION, "Author"),
    (SUMMARY_INFORMATION, "Category"),
    (SUMMARY_INFORMATION, "Comments"),
    (DESIGN_TRACKING, "Part Number"),
    (DESIGN_TRACKING, "Description"),
    (DESIGN_TRACKING, "Revision Number"),
    (DESIGN_TRACKING, "Project"),
    (DESIGN_TRACKING, "Designer"),
    (DESIGN_TRACKING, "Engineer"),
];

pub(super) struct TabSelection {
    pub(super) active_tab: IpartTab,
    pub(super) selected_param: Option<u64>,
    pub(super) selected_property: Option<usize>,
    pub(super) selected_feature: Option<u64>,
    pub(super) selected_column: Option<String>,
    pub(super) other_rename_buffers: BTreeMap<String, String>,
}

impl Default for TabSelection {
    fn default() -> Self {
        Self {
            active_tab: IpartTab::Parameters,
            selected_param: None,
            selected_property: None,
            selected_feature: None,
            selected_column: None,
            other_rename_buffers: BTreeMap::new(),
        }
    }
}

pub(super) fn draw_tabs(
    ui: &Ui,
    browser: &GuiModelBrowser,
    draft: &mut IpartFactory,
    sel: &mut TabSelection,
) {
    let tabs = [
        (IpartTab::Parameters, "Parameters"),
        (IpartTab::Properties, "Properties"),
        (IpartTab::Suppression, "Suppression"),
        (IpartTab::Other, "Other"),
    ];
    for (idx, (tab, label)) in tabs.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let active = sel.active_tab == tab;
        let _tint = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::TabActive),
            )
        });
        if ui.button(label) {
            sel.active_tab = tab;
        }
    }
    ui.separator();
    match sel.active_tab {
        IpartTab::Parameters => draw_parameters_tab(ui, browser, draft, sel),
        IpartTab::Properties => draw_properties_tab(ui, draft, sel),
        IpartTab::Suppression => draw_suppression_tab(ui, browser, draft, sel),
        IpartTab::Other => draw_other_tab(ui, draft, sel),
    }
}

fn draw_parameters_tab(
    ui: &Ui,
    browser: &GuiModelBrowser,
    draft: &mut IpartFactory,
    sel: &mut TabSelection,
) {
    let available: Vec<_> = browser
        .ipart_parameters
        .iter()
        .filter(|param| {
            !draft.columns.iter().any(|col| {
                matches!(
                    col.kind,
                    IpartColumnKind::Parameter { parameter_id } if parameter_id == param.parameter_id
                )
            })
        })
        .collect();
    if sel
        .selected_param
        .is_none_or(|id| !available.iter().any(|p| p.parameter_id == id))
    {
        sel.selected_param = available.first().map(|p| p.parameter_id);
    }

    ui.child_window("##ipart-param-left")
        .size([240., 130.])
        .border(true)
        .build(|| {
            for param in &available {
                let label = param.source_label();
                let is_selected = sel.selected_param == Some(param.parameter_id);
                if ui
                    .selectable_config(format!("{label}##param-src-{}", param.parameter_id))
                    .selected(is_selected)
                    .build()
                {
                    sel.selected_param = Some(param.parameter_id);
                }
            }
        });
    ui.same_line();
    let (add_clicked, rem_clicked) = draw_transfer_buttons(
        ui,
        "param",
        sel.selected_param.is_some(),
        sel.selected_column
            .as_deref()
            .is_some_and(|id| id.starts_with("param:")),
    );
    if add_clicked
        && let Some(id) = sel.selected_param
        && let Some(param) = browser
            .ipart_parameters
            .iter()
            .find(|p| p.parameter_id == id)
    {
        draft.add_parameter_column(param.parameter_id, &param.name, &param.display_value);
    }
    if rem_clicked && let Some(col_id) = sel.selected_column.take() {
        draft.remove_column(&col_id);
    }
    ui.same_line();
    draw_added_column_list(ui, "##ipart-param-right", draft, sel, |kind| {
        matches!(kind, IpartColumnKind::Parameter { .. })
    });
}

fn draw_properties_tab(ui: &Ui, draft: &mut IpartFactory, sel: &mut TabSelection) {
    let available: Vec<(usize, &str, &str)> = STANDARD_PROPERTIES
        .iter()
        .enumerate()
        .filter(|(_, (set, name))| {
            !draft.columns.iter().any(|col| {
                matches!(
                    &col.kind,
                    IpartColumnKind::Property { set: s, name: n } if s == set && n == name
                )
            })
        })
        .map(|(idx, &(set, name))| (idx, set, name))
        .collect();
    if sel
        .selected_property
        .is_none_or(|idx| !available.iter().any(|(i, _, _)| *i == idx))
    {
        sel.selected_property = available.first().map(|(i, _, _)| *i);
    }

    ui.child_window("##ipart-prop-left")
        .size([240., 130.])
        .border(true)
        .build(|| {
            for (idx, _set, name) in &available {
                let is_selected = sel.selected_property == Some(*idx);
                if ui
                    .selectable_config(format!("{name}##prop-src-{idx}"))
                    .selected(is_selected)
                    .build()
                {
                    sel.selected_property = Some(*idx);
                }
            }
        });
    ui.same_line();
    let (add_clicked, rem_clicked) = draw_transfer_buttons(
        ui,
        "prop",
        sel.selected_property.is_some(),
        sel.selected_column
            .as_deref()
            .is_some_and(|id| id.starts_with("prop:")),
    );
    if add_clicked
        && let Some(idx) = sel.selected_property
        && let Some(&(set, name)) = STANDARD_PROPERTIES.get(idx)
    {
        draft.add_property_column(set, name, "");
    }
    if rem_clicked && let Some(col_id) = sel.selected_column.take() {
        draft.remove_column(&col_id);
    }
    ui.same_line();
    draw_added_column_list(ui, "##ipart-prop-right", draft, sel, |kind| {
        matches!(kind, IpartColumnKind::Property { .. })
    });
}

fn draw_suppression_tab(
    ui: &Ui,
    browser: &GuiModelBrowser,
    draft: &mut IpartFactory,
    sel: &mut TabSelection,
) {
    let available: Vec<_> = browser
        .features
        .iter()
        .filter(|feat| {
            !draft.columns.iter().any(|col| {
                matches!(
                    col.kind,
                    IpartColumnKind::Suppression { feature_id } if feature_id == feat.id.0
                )
            })
        })
        .collect();
    if sel
        .selected_feature
        .is_none_or(|id| !available.iter().any(|f| f.id.0 == id))
    {
        sel.selected_feature = available.first().map(|f| f.id.0);
    }

    ui.child_window("##ipart-sup-left")
        .size([240., 130.])
        .border(true)
        .build(|| {
            for feat in &available {
                let is_selected = sel.selected_feature == Some(feat.id.0);
                if ui
                    .selectable_config(format!("{}##sup-src-{}", feat.name, feat.id.0))
                    .selected(is_selected)
                    .build()
                {
                    sel.selected_feature = Some(feat.id.0);
                }
            }
        });
    ui.same_line();
    let (add_clicked, rem_clicked) = draw_transfer_buttons(
        ui,
        "sup",
        sel.selected_feature.is_some(),
        sel.selected_column
            .as_deref()
            .is_some_and(|id| id.starts_with("suppress:")),
    );
    if add_clicked
        && let Some(id) = sel.selected_feature
        && let Some(feat) = browser.features.iter().find(|f| f.id.0 == id)
    {
        draft.add_suppression_column(feat.id.0, &feat.name, feat.suppressed);
    }
    if rem_clicked && let Some(col_id) = sel.selected_column.take() {
        draft.remove_column(&col_id);
    }
    ui.same_line();
    draw_added_column_list(ui, "##ipart-sup-right", draft, sel, |kind| {
        matches!(kind, IpartColumnKind::Suppression { .. })
    });
}

fn draw_other_tab(ui: &Ui, draft: &mut IpartFactory, sel: &mut TabSelection) {
    let other_cols: Vec<(String, String)> = draft
        .columns
        .iter()
        .filter(|col| matches!(col.kind, IpartColumnKind::Other { .. }))
        .map(|col| (col.id.clone(), col.header.clone()))
        .collect();
    ui.child_window("##ipart-other-list")
        .size([540., 130.])
        .border(true)
        .build(|| {
            for (col_id, header) in &other_cols {
                let buf = sel
                    .other_rename_buffers
                    .entry(col_id.clone())
                    .or_insert_with(|| header.clone());
                ui.set_next_item_width(240.);
                let committed = ui
                    .input_text(format!("##other-name-{col_id}"), buf)
                    .enter_returns_true(true)
                    .build();
                if (committed || ui.is_item_deactivated_after_edit())
                    && !draft.rename_other_column(col_id, buf)
                {
                    *buf = header.clone();
                }
            }
            if ui.button("Click here to add value") {
                let col_id = draft.add_other_column();
                if let Some(col) = draft.columns.iter().find(|c| c.id == col_id) {
                    sel.other_rename_buffers.insert(col_id, col.header.clone());
                }
            }
        });
}

fn draw_transfer_buttons(ui: &Ui, tag: &str, can_add: bool, can_remove: bool) -> (bool, bool) {
    let _group = ui.begin_group();
    let _dis_add = ui.begin_disabled(!can_add);
    let add_clicked = ui.button(format!(">>##ipart-add-{tag}"));
    drop(_dis_add);
    let _dis_rem = ui.begin_disabled(!can_remove);
    let rem_clicked = ui.button(format!("<<##ipart-rem-{tag}"));
    drop(_dis_rem);
    (add_clicked, rem_clicked)
}

fn draw_added_column_list(
    ui: &Ui,
    window_id: &str,
    draft: &IpartFactory,
    sel: &mut TabSelection,
    filter: impl Fn(&IpartColumnKind) -> bool,
) {
    ui.child_window(window_id)
        .size([240., 130.])
        .border(true)
        .build(|| {
            for col in draft.columns.iter().filter(|c| filter(&c.kind)) {
                let is_selected = sel.selected_column.as_deref() == Some(col.id.as_str());
                if ui
                    .selectable_config(format!("{}##col-dst-{}", col.header, col.id))
                    .selected(is_selected)
                    .build()
                {
                    sel.selected_column = Some(col.id.clone());
                }
            }
        });
}
