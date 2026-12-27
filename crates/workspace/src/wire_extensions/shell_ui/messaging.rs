// SPDX-License-Identifier: GPL-2.0-only
//! Progress bars, balloon tips, and prompts: `progress.*`, `balloonTip.*`, `prompts.*`
//! (#4217, #4423).

use super::panels::{PanelStore, Reply};
use crate::{
    addin_notices::AddInNotice,
    host::{decode_wire_arguments as decode, encode_wire_reply as encode},
};
use oblikovati_api::{Error, types::PROMPT_ALLOW_REMEMBER, wire::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const PROGRESS_METHODS: [&str; 3] = [
    METHOD_PROGRESS_BEGIN,
    METHOD_PROGRESS_UPDATE,
    METHOD_PROGRESS_END,
];

pub const BALLOON_TIP_METHODS: [&str; 2] = [METHOD_BALLOON_TIP_REGISTER, METHOD_BALLOON_TIP_SHOW];

pub const PROMPT_METHODS: [&str; 1] = [METHOD_PROMPTS_SHOW];

/// What a person told the application to remember. It stays after a restart.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub(crate) struct DialogMemory {
    /// The answer of each prompt that must not ask again.
    pub(crate) answers: BTreeMap<String, String>,
    /// The tips that must not appear again.
    pub(crate) hidden_tips: BTreeSet<String>,
}

impl PanelStore {
    pub(super) fn answer_message(&mut self, method: &str, request: &[u8]) -> Option<Reply> {
        Some(match method {
            METHOD_PROGRESS_BEGIN => self.begin_progress(request),
            METHOD_PROGRESS_UPDATE => self.update_progress(request),
            METHOD_PROGRESS_END => self.end_progress(request),
            METHOD_BALLOON_TIP_REGISTER => self.register_balloon_tip(request),
            METHOD_BALLOON_TIP_SHOW => self.show_balloon_tip(request),
            METHOD_PROMPTS_SHOW => self.show_prompt(request),
            _ => return None,
        })
    }

    fn begin_progress(&mut self, request: &[u8]) -> Reply {
        let args: BeginProgressArgs = decode(METHOD_PROGRESS_BEGIN, request)?;
        not_negative(METHOD_PROGRESS_BEGIN, "steps", args.steps)?;
        self.last_progress += 1;
        let id = self.last_progress;
        let now = UpdateProgressArgs {
            id,
            step: 0,
            message: args.message.clone(),
        };
        self.specs.progress.push((args, now));
        encode(&BeginProgressResult { id })
    }

    fn update_progress(&mut self, request: &[u8]) -> Reply {
        let args: UpdateProgressArgs = decode(METHOD_PROGRESS_UPDATE, request)?;
        not_negative(METHOD_PROGRESS_UPDATE, "step", args.step)?;
        let mut bars = self.specs.progress.iter_mut();
        let (begin, now) = bars
            .find(|(_, now)| now.id == args.id)
            .ok_or_else(|| unknown_progress(METHOD_PROGRESS_UPDATE, args.id))?;
        now.step = match begin.steps {
            0 => args.step,
            steps => args.step.min(steps),
        };
        if !args.message.is_empty() {
            now.message = args.message;
        }
        encode(&UpdateProgressResult {
            ok: true,
            cancelled: self.cancelled_progress.contains(&args.id),
        })
    }

    fn end_progress(&mut self, request: &[u8]) -> Reply {
        let args: EndProgressArgs = decode(METHOD_PROGRESS_END, request)?;
        let before = self.specs.progress.len();
        self.specs.progress.retain(|(_, now)| now.id != args.id);
        if self.specs.progress.len() == before {
            return Err(unknown_progress(METHOD_PROGRESS_END, args.id));
        }
        self.cancelled_progress.remove(&args.id);
        encode(&OKResult { ok: true })
    }

    /// The add-in sees the cancellation in its next update, and stops the work itself.
    pub(super) fn cancel_progress(&mut self, bar: i64) -> Result<(), Error> {
        if !self.specs.progress.iter().any(|(_, now)| now.id == bar) {
            return Err(unknown_progress("add-in progress", bar));
        }
        if self.cancelled_progress.insert(bar) {
            self.tell(ProgressCancelledEvent {
                type_: EVENT_PROGRESS_CANCELLED.into(),
                id: bar,
            });
        }
        Ok(())
    }

    fn register_balloon_tip(&mut self, request: &[u8]) -> Reply {
        let args: RegisterBalloonTipArgs = decode(METHOD_BALLOON_TIP_REGISTER, request)?;
        if args.id.trim().is_empty() || args.title.trim().is_empty() {
            return Err(Error(format!(
                "balloonTip.register: id and title are required, got id={:?} title={:?}",
                args.id, args.title
            )));
        }
        let mut shown = self.specs.balloon_tips.iter_mut();
        if let Some(shown) = shown.find(|tip| tip.id == args.id) {
            shown.clone_from(&args);
        }
        self.known_tips.insert(args.id.clone(), args);
        encode(&OKResult { ok: true })
    }

    fn show_balloon_tip(&mut self, request: &[u8]) -> Reply {
        let args: ShowBalloonTipArgs = decode(METHOD_BALLOON_TIP_SHOW, request)?;
        let tip = self.known_tips.get(&args.id).cloned().ok_or_else(|| {
            Error(format!(
                "balloonTip.show: unknown balloon tip {:?}",
                args.id
            ))
        })?;
        let shown = !self.memory.hidden_tips.contains(&args.id);
        if shown {
            self.specs.balloon_tips.retain(|open| open.id != tip.id);
            self.specs.balloon_tips.push(tip);
        }
        encode(&ShowBalloonTipResult { shown })
    }

    /// A tip goes away when the person clicks it or closes it.
    pub(super) fn close_balloon_tip(&mut self, tip: &str) -> Result<(), Error> {
        let before = self.specs.balloon_tips.len();
        self.specs.balloon_tips.retain(|open| open.id != tip);
        if self.specs.balloon_tips.len() == before {
            return Err(Error(format!("balloon tip {tip:?}: expected an open tip")));
        }
        Ok(())
    }

    /// Close a notice of an add-in that stopped. A person can have answered it before.
    pub(crate) fn forget_notice(&mut self, notice: &AddInNotice) {
        self.revision += 1;
        match notice {
            AddInNotice::FileDialog(id) => self.specs.file_dialogs.retain(|open| open.id != *id),
            AddInNotice::Prompt(id) => self.specs.prompts.retain(|open| open.id != *id),
            AddInNotice::BalloonTip(id) => {
                self.known_tips.remove(id);
                self.specs.balloon_tips.retain(|open| open.id != *id);
            }
        }
    }

    fn show_prompt(&mut self, request: &[u8]) -> Reply {
        let args: ShowPromptArgs = decode(METHOD_PROMPTS_SHOW, request)?;
        check_prompt(&args)?;
        let answer = self.memory.answers.get(&args.id);
        let answer = answer.filter(|_| args.restriction == PROMPT_ALLOW_REMEMBER);
        if let Some(answer) = answer {
            return encode(&ShowPromptResult {
                resolved: true,
                answer: answer.clone(),
            });
        }
        // One window answers each caller that asks the same question.
        if !self.specs.prompts.iter().any(|open| open.id == args.id) {
            self.specs.prompts.push(args);
        }
        encode(&ShowPromptResult {
            resolved: false,
            answer: String::new(),
        })
    }

    pub(super) fn answer_prompt(
        &mut self,
        prompt: &str,
        answer: String,
        remembered: bool,
    ) -> Result<(), Error> {
        let asked = self.asked_prompt(prompt, &answer)?;
        let remembered = remembered && asked.restriction == PROMPT_ALLOW_REMEMBER;
        if remembered {
            let key = prompt.to_owned();
            self.memory.answers.insert(key, answer.clone());
        }
        self.specs.prompts.retain(|open| open.id != prompt);
        self.tell(prompt_answered_event(prompt, answer, remembered));
        Ok(())
    }
}

fn prompt_answered_event(prompt: &str, answer: String, remembered: bool) -> PromptAnsweredEvent {
    PromptAnsweredEvent {
        type_: EVENT_PROMPT_ANSWERED.into(),
        id: prompt.into(),
        answer,
        remembered,
    }
}

impl PanelStore {
    /// The open prompt that has a button with this answer.
    fn asked_prompt(&self, prompt: &str, answer: &String) -> Result<&ShowPromptArgs, Error> {
        let mut open = self.specs.prompts.iter();
        let asked = open
            .find(|open| open.id == prompt)
            .ok_or_else(|| Error(format!("prompt {prompt:?}: expected an open prompt")))?;
        let buttons = asked.buttons.as_deref().unwrap_or_default();
        if buttons.contains(answer) {
            return Ok(asked);
        }
        Err(Error(format!(
            "prompt {prompt:?}: answer {answer:?}: expected one of {buttons:?}"
        )))
    }
}

fn check_prompt(args: &ShowPromptArgs) -> Result<(), Error> {
    let buttons = args.buttons.as_deref().unwrap_or_default();
    if args.id.trim().is_empty() || args.message.trim().is_empty() || buttons.is_empty() {
        return Err(Error(format!(
            "prompts.show: id, message, and buttons are required, got id={:?}",
            args.id
        )));
    }
    let chosen = usize::try_from(args.default).ok();
    if chosen.is_none_or(|index| index >= buttons.len()) {
        return Err(Error(format!(
            "prompts.show: default {} out of range of {} buttons",
            args.default,
            buttons.len()
        )));
    }
    Ok(())
}

fn not_negative(method: &str, name: &str, value: i64) -> Result<(), Error> {
    if value < 0 {
        return Err(Error(format!("{method}: {name} must be >= 0, got {value}")));
    }
    Ok(())
}

fn unknown_progress(method: &str, id: i64) -> Error {
    Error(format!("{method}: unknown progress id {id}"))
}
