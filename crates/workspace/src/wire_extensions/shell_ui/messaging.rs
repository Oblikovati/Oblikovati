// SPDX-License-Identifier: GPL-2.0-only
//! Headless session state and wire handlers for `errors.*`, `progress.*`,
//! `balloonTip.*`, `status.*`, and `prompts.*` (#4217).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{MessageSeverity, PROMPT_ALWAYS_ASK, SEVERITY_ERROR, SEVERITY_WARNING},
    wire::*,
};
use std::collections::BTreeMap;

/// Error/message-center methods wired on `FileHost`.
pub const ERROR_METHODS: [&str; 6] = [
    METHOD_ERRORS_ADD_MESSAGE,
    METHOD_ERRORS_BEGIN_SECTION,
    METHOD_ERRORS_END_SECTION,
    METHOD_ERRORS_LIST,
    METHOD_ERRORS_CLEAR,
    METHOD_ERRORS_SHOW,
];

/// Progress-bar lifecycle methods wired on `FileHost`.
pub const PROGRESS_METHODS: [&str; 3] = [
    METHOD_PROGRESS_BEGIN,
    METHOD_PROGRESS_UPDATE,
    METHOD_PROGRESS_END,
];

/// Balloon-tip notification methods wired on `FileHost`.
pub const BALLOON_TIP_METHODS: [&str; 2] = [METHOD_BALLOON_TIP_REGISTER, METHOD_BALLOON_TIP_SHOW];

/// Status-bar text methods wired on `FileHost`.
pub const STATUS_METHODS: [&str; 2] = [METHOD_STATUS_GET_TEXT, METHOD_STATUS_SET_TEXT];

/// User-prompt methods wired on `FileHost`.
pub const PROMPT_METHODS: [&str; 1] = [METHOD_PROMPTS_SHOW];

#[derive(Default)]
struct MessageSectionNode {
    id: i64,
    title: String,
    messages: Vec<MessageEntry>,
    children: Vec<MessageSectionNode>,
}

impl MessageSectionNode {
    fn to_view(&self) -> MessageSectionView {
        MessageSectionView {
            title: self.title.clone(),
            messages: (!self.messages.is_empty()).then(|| self.messages.clone()),
            sections: (!self.children.is_empty())
                .then(|| self.children.iter().map(Self::to_view).collect()),
        }
    }

    fn find_mut(&mut self, id: i64) -> Option<&mut Self> {
        if self.id == id {
            return Some(self);
        }
        for child in &mut self.children {
            if let Some(found) = child.find_mut(id) {
                return Some(found);
            }
        }
        None
    }

    fn has_severity(&self, target: MessageSeverity) -> bool {
        self.messages.iter().any(|entry| entry.severity == target)
            || self.children.iter().any(|child| child.has_severity(target))
    }
}

struct ProgressTask {
    steps: i64,
    step: i64,
    message: String,
    cancelled: bool,
}

#[derive(Clone)]
struct BalloonTipRecord {
    title: String,
    text: String,
    icon: String,
    shown_count: u64,
}

#[derive(Clone)]
struct PendingPrompt {
    id: String,
    message: String,
    buttons: Vec<String>,
    default_index: i64,
}

/// Headless state for messaging, status bar, progress, balloon tips, and prompts.
pub(crate) struct MessagingState {
    status_text: String,
    root_section: MessageSectionNode,
    section_stack: Vec<i64>,
    next_section_id: i64,
    last_message: String,
    message_center_open: bool,
    next_progress_id: i64,
    progress_tasks: BTreeMap<i64, ProgressTask>,
    balloon_tips: BTreeMap<String, BalloonTipRecord>,
    pending_prompts: Vec<PendingPrompt>,
    remembered_prompts: BTreeMap<String, String>,
}

impl Default for MessagingState {
    fn default() -> Self {
        Self {
            status_text: String::new(),
            root_section: MessageSectionNode::default(),
            section_stack: vec![0],
            next_section_id: 1,
            last_message: String::new(),
            message_center_open: false,
            next_progress_id: 1,
            progress_tasks: BTreeMap::new(),
            balloon_tips: BTreeMap::new(),
            pending_prompts: Vec::new(),
            remembered_prompts: BTreeMap::new(),
        }
    }
}

impl MessagingState {
    pub(crate) fn dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_STATUS_SET_TEXT => Some(self.set_status_text(request)),
            METHOD_STATUS_GET_TEXT => Some(encode(&StatusTextResult {
                text: self.status_text.clone(),
            })),
            METHOD_PROGRESS_BEGIN => Some(self.begin_progress(request)),
            METHOD_PROGRESS_UPDATE => Some(self.update_progress(request)),
            METHOD_PROGRESS_END => Some(self.end_progress(request)),
            METHOD_BALLOON_TIP_REGISTER => Some(self.register_balloon_tip(request)),
            METHOD_BALLOON_TIP_SHOW => Some(self.show_balloon_tip(request)),
            METHOD_PROMPTS_SHOW => Some(self.show_prompt(request)),
            METHOD_ERRORS_ADD_MESSAGE => Some(self.add_error_message(request)),
            METHOD_ERRORS_BEGIN_SECTION => Some(self.begin_section(request)),
            METHOD_ERRORS_END_SECTION => Some(self.end_section(request)),
            METHOD_ERRORS_LIST => Some(self.list_errors()),
            METHOD_ERRORS_CLEAR => Some(self.clear_errors()),
            METHOD_ERRORS_SHOW => {
                self.message_center_open = true;
                Some(encode(&OKResult { ok: true }))
            }
            _ => None,
        }
    }

    fn set_status_text(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: SetStatusTextArgs = decode(METHOD_STATUS_SET_TEXT, request)?;
        self.status_text = args.text;
        encode(&OKResult { ok: true })
    }

    fn begin_progress(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BeginProgressArgs = decode(METHOD_PROGRESS_BEGIN, request)?;
        if args.steps < 0 {
            return Err(Error(format!(
                "progress.begin: steps must be >= 0, got {}",
                args.steps
            )));
        }
        let id = self.next_progress_id;
        self.next_progress_id += 1;
        self.progress_tasks.insert(
            id,
            ProgressTask {
                steps: args.steps,
                step: 0,
                message: args.message,
                cancelled: false,
            },
        );
        encode(&BeginProgressResult { id })
    }

    fn update_progress(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: UpdateProgressArgs = decode(METHOD_PROGRESS_UPDATE, request)?;
        let task = self
            .progress_tasks
            .get_mut(&args.id)
            .ok_or_else(|| Error(format!("progress.update: unknown progress id {}", args.id)))?;
        if args.step < 0 {
            return Err(Error(format!(
                "progress.update: step must be >= 0, got {}",
                args.step
            )));
        }
        task.step = if task.steps > 0 {
            args.step.min(task.steps)
        } else {
            args.step
        };
        if !args.message.is_empty() {
            task.message = args.message;
        }
        encode(&UpdateProgressResult {
            ok: true,
            cancelled: task.cancelled,
        })
    }

    fn end_progress(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: EndProgressArgs = decode(METHOD_PROGRESS_END, request)?;
        if self.progress_tasks.remove(&args.id).is_none() {
            return Err(Error(format!(
                "progress.end: unknown progress id {}",
                args.id
            )));
        }
        encode(&OKResult { ok: true })
    }

    fn register_balloon_tip(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: RegisterBalloonTipArgs = decode(METHOD_BALLOON_TIP_REGISTER, request)?;
        if args.id.trim().is_empty() || args.title.trim().is_empty() {
            return Err(Error(format!(
                "balloonTip.register: id and title are required, got id={:?} title={:?}",
                args.id, args.title
            )));
        }
        self.balloon_tips.insert(
            args.id,
            BalloonTipRecord {
                title: args.title,
                text: args.text,
                icon: args.icon,
                shown_count: 0,
            },
        );
        encode(&OKResult { ok: true })
    }

    fn show_balloon_tip(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ShowBalloonTipArgs = decode(METHOD_BALLOON_TIP_SHOW, request)?;
        let tip = self.balloon_tips.get_mut(&args.id).ok_or_else(|| {
            Error(format!(
                "balloonTip.show: unknown balloon tip {:?}",
                args.id
            ))
        })?;
        tip.shown_count += 1;
        let _ = (&tip.title, &tip.text, &tip.icon);
        encode(&ShowBalloonTipResult { shown: true })
    }

    fn show_prompt(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: ShowPromptArgs = decode(METHOD_PROMPTS_SHOW, request)?;
        let buttons = args.buttons.unwrap_or_default();
        if args.id.trim().is_empty() || args.message.trim().is_empty() || buttons.is_empty() {
            return Err(Error(format!(
                "prompts.show: id, message, and buttons are required, got id={:?}",
                args.id
            )));
        }
        let button_count = i64::try_from(buttons.len()).unwrap_or(i64::MAX);
        if args.default < 0 || args.default >= button_count {
            return Err(Error(format!(
                "prompts.show: default {} out of range of {} buttons",
                args.default,
                buttons.len()
            )));
        }
        if args.restriction != PROMPT_ALWAYS_ASK
            && let Some(answer) = self.remembered_prompts.get(&args.id)
        {
            return encode(&ShowPromptResult {
                resolved: true,
                answer: answer.clone(),
            });
        }
        if !self.pending_prompts.iter().any(|item| item.id == args.id) {
            self.pending_prompts.push(PendingPrompt {
                id: args.id,
                message: args.message,
                buttons,
                default_index: args.default,
            });
            let _ = self
                .pending_prompts
                .last()
                .map(|p| (&p.message, &p.buttons, p.default_index));
        }
        encode(&ShowPromptResult {
            resolved: false,
            answer: String::new(),
        })
    }

    fn add_error_message(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: AddErrorMessageArgs = decode(METHOD_ERRORS_ADD_MESSAGE, request)?;
        let current_id = self.section_stack.last().copied().unwrap_or(0);
        self.last_message = args.text.clone();
        if let Some(section) = self.root_section.find_mut(current_id) {
            section.messages.push(MessageEntry {
                text: args.text,
                severity: args.severity,
            });
        }
        encode(&OKResult { ok: true })
    }

    fn begin_section(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BeginMessageSectionArgs = decode(METHOD_ERRORS_BEGIN_SECTION, request)?;
        let section_id = self.next_section_id;
        self.next_section_id += 1;
        let parent_id = self.section_stack.last().copied().unwrap_or(0);
        if let Some(parent) = self.root_section.find_mut(parent_id) {
            parent.children.push(MessageSectionNode {
                id: section_id,
                title: args.title,
                messages: Vec::new(),
                children: Vec::new(),
            });
        }
        self.section_stack.push(section_id);
        encode(&BeginMessageSectionResult {
            section: section_id,
        })
    }

    fn end_section(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: EndMessageSectionArgs = decode(METHOD_ERRORS_END_SECTION, request)?;
        let active = self.section_stack.last().copied().unwrap_or(0);
        if active == 0 || active != args.section {
            return Err(Error(format!(
                "errors.endSection: section {} does not match active section {active}",
                args.section
            )));
        }
        self.section_stack.pop();
        encode(&OKResult { ok: true })
    }

    fn list_errors(&self) -> Result<Vec<u8>, Error> {
        encode(&ListErrorsResult {
            root: self.root_section.to_view(),
            has_errors: self.root_section.has_severity(SEVERITY_ERROR),
            has_warnings: self.root_section.has_severity(SEVERITY_WARNING),
            last_message: self.last_message.clone(),
        })
    }

    fn clear_errors(&mut self) -> Result<Vec<u8>, Error> {
        self.root_section = MessageSectionNode::default();
        self.section_stack = vec![0];
        self.last_message.clear();
        encode(&OKResult { ok: true })
    }
}
