// SPDX-License-Identifier: GPL-2.0-only
//! Match and draw filtered model-browser rows.
use super::super::browser_origin;
use super::{BrowserView, search_field::MatchStep};
use super::{
    GuiBrowserKind, GuiCommandState, GuiModelBrowser, GuiShellAction, ORIGIN_ROWS, Ui, drawing_tree,
};
use super::{HIGHLIGHT, NO_RESULTS, match_range};
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_feature::edit::is_feature_selected;
use crate::browser::GuiBrowserFeature;
use oblikovati_foundation::DatumFeatureId;

/// One line of a search's results: a match, or a row above one, kept so its place can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ResultRow {
    pub(super) depth: usize,
    pub(super) text: String,
    pub(super) is_match: bool,
    expandable: bool,
    pub(super) item: ResultItem,
}
/// What a click on a row of the results selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResultItem {
    Nothing,
    /// The place in the list of the origin.
    Origin(usize),
    Feature(DatumFeatureId),
}
fn no_item(_: usize) -> ResultItem {
    ResultItem::Nothing
}
/// A feature shows where it lives in the tree: under its solid, and among the features.
pub(super) fn matching_rows(browser: &GuiModelBrowser, query: &str) -> Vec<ResultRow> {
    let mut results = Vec::new();
    match_bodies(&mut results, browser, query);
    if browser.has_origin {
        let item = ResultItem::Origin;
        push_matching_branch(&mut results, "Origin", &ORIGIN_ROWS, query, item);
    }
    let sketches: Vec<&str> = browser.sketches.iter().map(|r| r.name.as_str()).collect();
    push_matching_branch(&mut results, "Sketches", &sketches, query, no_item);
    let features: Vec<&str> = browser.features.iter().map(|r| r.name.as_str()).collect();
    push_matching_branch(&mut results, "Features", &features, query, |place| {
        ResultItem::Feature(browser.features[place].id)
    });
    results.extend(matching_occurrences(&browser.occurrences, query, 0));
    results
}
fn match_bodies(results: &mut Vec<ResultRow>, browser: &GuiModelBrowser, query: &str) {
    if browser.bodies.is_empty() {
        return;
    }
    if match_range("Solid Bodies", query).is_some() {
        let bodies: Vec<&str> = browser.bodies.iter().map(|b| b.name.as_str()).collect();
        return push_matching_branch(results, "Solid Bodies", &bodies, query, no_item);
    }
    let bodies = matching_bodies(browser, query);
    if !bodies.is_empty() {
        results.push(plain_row(0, "Solid Bodies".into(), false));
        for (body, feature) in bodies {
            push_matching_body(results, body, feature, query);
        }
    }
}
fn plain_row(depth: usize, text: String, is_match: bool) -> ResultRow {
    ResultRow {
        depth,
        text,
        is_match,
        expandable: false,
        item: ResultItem::Nothing,
    }
}
fn matching_bodies<'a>(
    browser: &'a GuiModelBrowser,
    query: &str,
) -> Vec<(&'a str, &'a GuiBrowserFeature)> {
    let is_found = |name: &str| match_range(name, query).is_some();
    let bodies = browser.bodies.iter().filter_map(|body| {
        let feature = browser.features.iter().find(|row| row.id == body.feature)?;
        let shown = is_found(&feature.name) || is_found(&body.name);
        shown.then_some((body.name.as_str(), feature))
    });
    bodies.collect()
}
fn push_matching_body(
    results: &mut Vec<ResultRow>,
    body: &str,
    feature: &GuiBrowserFeature,
    query: &str,
) {
    let item = ResultItem::Feature(feature.id);
    if match_range(body, query).is_none() {
        results.push(plain_row(1, body.to_owned(), false));
        let mut row = child_result_row(&feature.name, true, item);
        row.depth = 2;
        return results.push(row);
    }
    let start = results.len();
    push_matching_branch(results, body, &[&feature.name], query, |_| item);
    for row in &mut results[start..] {
        row.depth += 1;
    }
}
fn push_matching_branch(
    results: &mut Vec<ResultRow>,
    branch: &str,
    children: &[&str],
    query: &str,
    item: impl Fn(usize) -> ResultItem,
) {
    let hit = match_range(branch, query).is_some();
    let rows = matching_children(children, query, hit);
    if !rows.is_empty() || hit {
        results.push(branch_result_row(branch, hit));
        results.extend(
            rows.into_iter()
                .map(|(i, t)| child_result_row(t, !hit, item(i))),
        );
    }
}

fn matching_children<'a>(children: &[&'a str], query: &str, hit: bool) -> Vec<(usize, &'a str)> {
    children
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, n)| hit || match_range(n, query).is_some())
        .collect()
}

fn branch_result_row(text: &str, hit: bool) -> ResultRow {
    ResultRow {
        depth: 0,
        text: text.into(),
        is_match: hit,
        expandable: hit,
        item: ResultItem::Nothing,
    }
}

fn child_result_row(text: &str, is_match: bool, item: ResultItem) -> ResultRow {
    ResultRow {
        depth: 1,
        text: text.into(),
        is_match,
        expandable: false,
        item,
    }
}
fn matching_occurrences(
    rows: &[crate::GuiBrowserOccurrence],
    query: &str,
    depth: usize,
) -> Vec<ResultRow> {
    let mut results = Vec::new();
    for row in rows {
        let children = matching_occurrences(&row.children, query, depth + 1);
        let is_match = match_range(&row.name, query).is_some();
        if is_match || !children.is_empty() {
            results.push(plain_row(depth, row.name.clone(), is_match));
            results.extend(children);
        }
    }
    results
}
/// A drawing's rows under the branches that hold them; a branch with no match is left out.
pub(super) fn matching_branches(
    drawing: Option<&crate::declarative::view_models::drawing::GuiDrawingDocument>,
    query: &str,
) -> Vec<drawing_tree::DrawingBranch> {
    drawing_tree::drawing_tree(drawing)
        .into_iter()
        .map(|(branch, rows)| {
            let matches = rows
                .into_iter()
                .filter(|row| match_range(row, query).is_some())
                .collect();
            (branch, matches)
        })
        .filter(|(_, rows): &drawing_tree::DrawingBranch| !rows.is_empty())
        .collect()
}
/// A feature can have a row under its solid and one more among the features, and it counts once.
fn found_features(rows: &[ResultRow]) -> Vec<DatumFeatureId> {
    let mut found = Vec::new();
    for row in rows.iter().filter(|row| row.is_match) {
        match row.item {
            ResultItem::Feature(id) if !found.contains(&id) => found.push(id),
            _ => {}
        }
    }
    found
}
/// The match after the selected one, or before it. After the last match comes the first one.
pub(super) fn stepped_match(
    browser: &GuiModelBrowser,
    rows: &[ResultRow],
    step: MatchStep,
) -> Option<DatumFeatureId> {
    let found = found_features(rows);
    let count = found.len();
    let selected = found
        .iter()
        .position(|id| is_feature_selected(browser, *id));
    let place = match (step, selected) {
        (MatchStep::Next, None) => 0,
        (MatchStep::Next, Some(at)) => (at + 1) % count,
        (MatchStep::Previous, at) => (at.unwrap_or(0) + count).checked_sub(1)? % count,
    };
    found.get(place).copied()
}
/// Draw the rows a query leaves, each with its match marked; example: `search_results(ui, browser, "work")`.
pub(crate) fn search_results(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    query: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if browser.kind == GuiBrowserKind::Drawing {
        let front = state.document;
        let drawing = front.and_then(|id| state.drawing_documents.get(&id));
        return drawing_results(ui, drawing, query);
    }
    let rows = matching_rows(browser, query);
    if rows.is_empty() {
        return ui.muted_text(NO_RESULTS);
    }
    step_to_match((state, browser), view.match_step.take(), &rows, actions);
    draw_matching_rows(ui, state, view, actions, &rows, query);
}
fn step_to_match(
    (state, browser): (&GuiCommandState, &GuiModelBrowser),
    step: Option<MatchStep>,
    rows: &[ResultRow],
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(feature) = step.and_then(|step| stepped_match(browser, rows, step)) {
        push_selection(state, feature, actions);
    }
}
fn push_selection(
    state: &GuiCommandState,
    feature: DatumFeatureId,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    actions.push(GuiShellAction::SelectBrowserFeature { document, feature });
}
fn draw_matching_rows(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    rows: &[ResultRow],
    query: &str,
) {
    let _filter = ui.push_id("##filtered-browser-results");
    let mut pos = 0;
    while pos < rows.len() {
        pos = draw_next_match(ui, state, view, actions, (rows, pos, query));
    }
}

fn draw_next_match(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    (rows, pos, query): (&[ResultRow], usize, &str),
) -> usize {
    let row = &rows[pos];
    if row.expandable {
        let next = branch_end(rows, pos);
        draw_parent(ui, state, view, actions, (row, &rows[pos + 1..next]), query);
        next
    } else {
        draw_row(ui, state, view, actions, row, query);
        pos + 1
    }
}

fn branch_end(rows: &[ResultRow], pos: usize) -> usize {
    let depth = rows[pos].depth;
    rows[pos + 1..]
        .iter()
        .position(|next| next.depth <= depth)
        .map_or(rows.len(), |offset| pos + 1 + offset)
}

fn draw_parent(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    (row, children): (&ResultRow, &[ResultRow]),
    query: &str,
) {
    let open = ui.tree_node_config(&row.text).push();
    crate::accessibility::record_tree_item(ui, &row.text, true);
    let label_offset = ui.current_font_size() + 2. * ui.clone_style().frame_padding[0];
    highlight_item(ui, &row.text, query, label_offset);
    if let Some(_open) = open {
        for child in children {
            draw_row(ui, state, view, actions, child, query);
        }
    }
}

fn draw_row(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    row: &ResultRow,
    query: &str,
) {
    let indent = row.depth as f32 * ui.current_font_size();
    if indent > 0. {
        ui.indent_by(indent);
    }
    draw_row_content(ui, state, view, actions, row, query);
    if indent > 0. {
        ui.unindent_by(indent);
    }
}

fn draw_row_content(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    row: &ResultRow,
    query: &str,
) {
    match (row.item, row.is_match) {
        (ResultItem::Origin(idx), _) => {
            draw_origin_result(ui, state, view, actions, row, query, idx);
        }
        (ResultItem::Feature(id), _) => feature_result(ui, state, (row, id), query, actions),
        (ResultItem::Nothing, true) => result_row(ui, &row.text, query),
        (ResultItem::Nothing, false) => {
            ui.muted_text(&row.text);
            crate::accessibility::record_tree_item(ui, &row.text, true);
        }
    }
}
/// A click selects the feature, as in the tree.
fn feature_result(
    ui: &Ui,
    state: &GuiCommandState,
    (row, feature): (&ResultRow, DatumFeatureId),
    query: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let browser = state.browser.as_ref();
    let is_selected = browser.is_some_and(|browser| is_feature_selected(browser, feature));
    let _id = ui.push_id(format!("result-{}-{}", row.depth, feature.0));
    let config = ui.choice_row_config(&row.text);
    if config.selected(is_selected).build() {
        push_selection(state, feature, actions);
    }
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, &row.text, true, Some(is_selected));
    if row.is_match {
        highlight_last_item(ui, &row.text, query);
    }
}
fn draw_origin_result(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    row: &ResultRow,
    query: &str,
    index: usize,
) {
    let muted = ui.style_color(imgui::StyleColor::TextDisabled);
    let color = (!row.is_match).then(|| ui.push_style_color(imgui::StyleColor::Text, muted));
    browser_origin::origin_row(ui, state, view, index, &row.text, actions);
    drop(color);
    if row.is_match {
        highlight_last_item(ui, &row.text, query);
    }
}
fn drawing_results(
    ui: &Ui,
    drawing: Option<&crate::declarative::view_models::drawing::GuiDrawingDocument>,
    query: &str,
) {
    let branches = matching_branches(drawing, query);
    if branches.is_empty() {
        ui.muted_text(NO_RESULTS);
        return;
    }
    for (branch, rows) in branches {
        ui.plain_text(&branch);
        crate::accessibility::record_tree_item(ui, &branch, true);
        ui.indent();
        for row in rows {
            result_row(ui, &row, query);
        }
        ui.unindent();
    }
}
fn result_row(ui: &Ui, row: &str, query: &str) {
    ui.plain_text(row);
    crate::accessibility::record_tree_item(ui, row, true);
    highlight_last_item(ui, row, query);
}
fn highlight_last_item(ui: &Ui, row: &str, query: &str) {
    highlight_item(ui, row, query, 0.);
}
fn highlight_item(ui: &Ui, row: &str, query: &str, label_offset: f32) {
    let found = match_range(row, query);
    let found = found.and_then(|found| Some((row.get(..found.start)?, row.get(found)?)));
    let Some((before, matched)) = found else {
        return;
    };
    let min = ui.item_rect_min();
    let left = min[0] + label_offset + ui.calc_text_size(before)[0];
    let right = left + ui.calc_text_size(matched)[0];
    let list = ui.get_window_draw_list();
    list.add_rect([left, min[1]], [right, ui.item_rect_max()[1]], HIGHLIGHT)
        .filled(true)
        .build();
}
