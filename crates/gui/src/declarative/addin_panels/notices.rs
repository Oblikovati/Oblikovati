// SPDX-License-Identifier: GPL-2.0-only
//! Progress bars, tips, and the message center of the add-ins (#4423).

use super::{pen::PanelPen, readouts, text_drafts::TextDrafts, windows::draw_answer};
use crate::{
    DeclarativeGuiEvent, GuiAccessibleRole as Role, accessible_controls::AccessibleControls,
    dockable_window::Window,
};
use imgui::{Condition, Ui, WindowFlags};
use oblikovati_api::{
    types::{
        CALLOUT_ERROR, CALLOUT_INFO, CALLOUT_WARNING, MessageSeverity, PANEL_CALLOUT, PANEL_GROUP,
        SEVERITY_ERROR, SEVERITY_WARNING,
    },
    wire::{
        BeginProgressArgs, ListErrorsResult, MessageEntry, MessageSectionView, PanelControlSpec,
        RegisterBalloonTipArgs, UpdateProgressArgs,
    },
};
use oblikovati_command_core::AddInPanelEvent;

const TIP_WIDTH: f32 = 300.;
const TIP_GAP: f32 = 12.;
const PROGRESS_WIDTH: f32 = 360.;
const MESSAGES_SIZE: [f32; 2] = [480., 360.];

struct MessageWindow;

type Out<'a> = &'a mut Vec<DeclarativeGuiEvent>;

/// A window that has the size of its content.
fn small_window(ui: &Ui, name: String, draw: impl FnOnce()) {
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::ALWAYS_AUTO_RESIZE;
    ui.window(name).flags(flags).build(draw);
}

/// Draw the open bars in the middle of the view; "Cancel" belongs to the innermost one.
pub(super) fn draw_progress(
    ui: &Ui,
    bars: &[(BeginProgressArgs, UpdateProgressArgs)],
    [left, top, right, bottom]: [f32; 4],
    (drafts, out): (&mut TextDrafts, Out),
) {
    let Some((_, innermost)) = bars.last() else {
        return;
    };
    let place = [(left + right) / 2., top + (bottom - top) * 0.75];
    crate::widget_abi::window_position_with_pivot(ui, place, [0.5; 2], Condition::Always);
    small_window(ui, "##addin-progress".into(), || {
        draw_progress_contents(ui, bars, innermost.id, (drafts, out));
    });
}

fn draw_progress_contents(
    ui: &Ui,
    bars: &[(BeginProgressArgs, UpdateProgressArgs)],
    innermost_id: i64,
    (drafts, out): (&mut TextDrafts, Out),
) {
    let mut pen = PanelPen {
        ui,
        panel: "progress",
        width: PROGRESS_WIDTH,
        drafts,
        out,
    };
    for (begin, now) in bars {
        readouts::progress_bar(&mut pen, &progress_control(begin, now));
    }
    if draw_answer(&mut pen, "Cancel", true) {
        pen.send(AddInPanelEvent::ProgressCancelled { bar: innermost_id });
    }
}

/// A bar without a number of steps has no known end.
pub(super) fn progress_control(
    begin: &BeginProgressArgs,
    now: &UpdateProgressArgs,
) -> PanelControlSpec {
    let progress = match begin.steps > 0 {
        true => now.step as f64 / begin.steps as f64,
        false => -1.,
    };
    PanelControlSpec {
        text: now.message.clone(),
        progress,
        ..Default::default()
    }
}

/// Draw the tips from the lower right corner of the view to the top.
pub(super) fn draw_tips(
    ui: &Ui,
    tips: &[RegisterBalloonTipArgs],
    [_, _, right, bottom]: [f32; 4],
    (drafts, out): (&mut TextDrafts, Out),
) {
    let mut low = bottom - TIP_GAP;
    for tip in tips {
        let place = [right - TIP_GAP, low];
        crate::widget_abi::window_position_with_pivot(ui, place, [1.; 2], Condition::Always);
        small_window(ui, format!("##addin-tip-{}", tip.id), || {
            draw_tip_window(ui, tip, &mut low, drafts, out);
        });
    }
}

fn draw_tip_window(
    ui: &Ui,
    tip: &RegisterBalloonTipArgs,
    low: &mut f32,
    drafts: &mut TextDrafts,
    out: Out,
) {
    let mut pen = PanelPen {
        ui,
        panel: "tip",
        width: TIP_WIDTH,
        drafts,
        out,
    };
    draw_tip(&mut pen, tip);
    *low -= ui.window_size()[1] + TIP_GAP;
}

fn draw_tip(pen: &mut PanelPen, spec: &RegisterBalloonTipArgs) {
    let tip = spec.id.clone();
    let title = pen.ui.choice_row_config(format!("{}##tip", spec.title));
    if title.size([pen.width, 0.]).build() {
        return pen.send(AddInPanelEvent::BalloonTipClicked { tip });
    }
    pen.text(&spec.text);
    for (label, suppressed) in [("Close", false), ("Do not show again", true)] {
        if draw_answer(pen, label, true) {
            let tip = tip.clone();
            pen.send(AddInPanelEvent::BalloonTipClosed { tip, suppressed });
        }
    }
}

/// Draw the message center until the person closes it.
pub(super) fn draw_messages(
    ui: &Ui,
    messages: Option<&ListErrorsResult>,
    (drafts, out): (&mut TextDrafts, Out),
) {
    let Some(messages) = messages else {
        return;
    };
    let mut open = true;
    MessageWindow::center_window(ui, "Messages###addin-messages", MESSAGES_SIZE);
    MessageWindow::window(ui, "Messages###addin-messages", &mut open)
        .build(|| draw_messages_body(ui, messages, drafts, out));
    if !open {
        out.push(DeclarativeGuiEvent::AddInPanel(
            AddInPanelEvent::MessagesClosed,
        ));
    }
}

fn draw_messages_body(ui: &Ui, messages: &ListErrorsResult, drafts: &mut TextDrafts, out: Out) {
    crate::accessibility::record_current_window(ui, Role::Dialog, "Messages");
    let width = ui.content_region_avail()[0];
    let mut pen = PanelPen {
        ui,
        panel: "messages",
        width,
        drafts,
        out,
    };
    pen.draw(&section_control(&messages.root));
}

/// A section of the message center as a group with one note for each message.
pub(super) fn section_control(section: &MessageSectionView) -> PanelControlSpec {
    let messages = section.messages.iter().flatten().map(message_control);
    let sections = section.sections.iter().flatten().map(section_control);
    PanelControlSpec {
        kind: PANEL_GROUP,
        title: section.title.clone(),
        children: Some(messages.chain(sections).collect()),
        ..Default::default()
    }
}

fn message_control(message: &MessageEntry) -> PanelControlSpec {
    PanelControlSpec {
        kind: PANEL_CALLOUT,
        text: message.text.clone(),
        callout_severity: callout_of(message.severity),
        ..Default::default()
    }
}

fn callout_of(severity: MessageSeverity) -> oblikovati_api::types::CalloutSeverity {
    match severity {
        SEVERITY_ERROR => CALLOUT_ERROR,
        SEVERITY_WARNING => CALLOUT_WARNING,
        _ => CALLOUT_INFO,
    }
}
