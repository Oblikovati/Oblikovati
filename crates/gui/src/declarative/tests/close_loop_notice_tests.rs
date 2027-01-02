// SPDX-License-Identifier: GPL-2.0-only
//! The instructions of Close Loop (#4430).

use super::browser_rows_tests::{Probe, assembly};
use crate::*;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

fn instructions() -> Probe {
    let mut probe = assembly();
    probe.request.commands.close_loop_notice = true;
    probe.find("Select connected curves until the loop is closed.");
    probe
}

#[test]
fn ok_keeps_the_frequency_before_the_selection_starts() {
    let _lease = crate::test_context::acquire();
    let mut probe = instructions();
    probe.press("Always show this message", GuiPointerButton::Left);
    probe.press("Suppress permanently", GuiPointerButton::Left);
    let answer = probe.press("OK", GuiPointerButton::Left);
    let expected = [
        GuiShellAction::SetPromptFrequency {
            prompt: ApplicationPrompt::CloseLoop,
            frequency: PromptFrequency::SuppressPermanently,
        },
        GuiShellAction::AnswerCloseLoop(true),
    ];
    assert_eq!(answer, expected);
}

#[test]
fn cancel_does_not_keep_the_frequency() {
    let _lease = crate::test_context::acquire();
    let mut probe = instructions();
    probe.press("Always show this message", GuiPointerButton::Left);
    probe.press("Suppress for this session", GuiPointerButton::Left);
    let answer = probe.press("Cancel", GuiPointerButton::Left);
    assert_eq!(answer, [GuiShellAction::AnswerCloseLoop(false)]);
}
