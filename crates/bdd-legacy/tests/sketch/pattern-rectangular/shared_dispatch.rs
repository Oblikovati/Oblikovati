// SPDX-License-Identifier: GPL-2.0-only
//! Dispatch helpers for BDD steps shared between `pattern-circular` and `pattern-rectangular`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;

fn rect_dialog_open() -> bool {
    diagnostics::window_geometry(h::PATTERN_WIN).is_some()
}

fn has_rect_pattern(world: &mut ApplicationWorld) -> bool {
    let g = h::sketch_geometry(world);
    world.state().sketch_circular_pattern.is_none()
        && g.circular_patterns().is_empty()
        && !g.rectangular_patterns().is_empty()
}

pub(in super::super) fn modal_out_of_range(world: &mut ApplicationWorld) -> bool {
    if diagnostics::window_geometry(h::WARNING_WIN).is_none() {
        return false;
    }
    let text = h::squeeze(&world.window_text(h::WARNING_WIN));
    assert!(
        text.contains("Theexpressionevaluatesoutoftheexpectedrange"),
        "unexpected warning text: {text}"
    );
    true
}

pub(in super::super) fn disable_fitted(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::click_dialog(world, "Fitted");
    true
}

pub(in super::super) fn reopen_edit_pattern(world: &mut ApplicationWorld) -> bool {
    if !has_rect_pattern(world) {
        return false;
    }
    h::open_edit_pattern(world, 1);
    true
}

pub(in super::super) fn cancel_unchanged(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::click_dialog(world, "Cancel");
    true
}

pub(in super::super) fn persisted_pattern_remains(world: &mut ApplicationWorld) -> bool {
    if !has_rect_pattern(world) {
        return false;
    }
    assert!(!h::sketch_geometry(world).rectangular_patterns().is_empty());
    true
}

pub(in super::super) fn expand_options(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::expand_options(world);
    true
}

pub(in super::super) fn expand_and_activate_suppress(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::expand_options(world);
    h::click_dialog(world, "Suppress");
    true
}

pub(in super::super) fn preview_becomes_continuous(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    assert!(h::pattern_overlay(world).suppressed_outlines.is_empty());
    true
}

pub(in super::super) fn reopen_and_expand(world: &mut ApplicationWorld) -> bool {
    if !has_rect_pattern(world) {
        return false;
    }
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
    true
}

pub(in super::super) fn assoc_and_fitted_checked(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    let g = h::sketch_geometry(world);
    assert!(g.rectangular_patterns()[1].definition.fitted);
    true
}

pub(in super::super) fn include_centroids(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::expand_options(world);
    h::click_dialog(world, "Include Centroids");
    true
}

pub(in super::super) fn select_base_points(world: &mut ApplicationWorld) -> bool {
    if !rect_dialog_open() {
        return false;
    }
    h::expand_options(world);
    h::click_dialog(world, "Include using occurrence base points");
    true
}
