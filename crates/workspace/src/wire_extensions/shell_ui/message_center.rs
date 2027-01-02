// SPDX-License-Identifier: GPL-2.0-only
//! The message center: `errors.*` (#4217, #4423).

use super::panels::{PanelStore, Reply};
use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{MessageSeverity, SEVERITY_ERROR, SEVERITY_WARNING},
    wire::*,
};

pub const ERROR_METHODS: [&str; 6] = [
    METHOD_ERRORS_ADD_MESSAGE,
    METHOD_ERRORS_BEGIN_SECTION,
    METHOD_ERRORS_END_SECTION,
    METHOD_ERRORS_LIST,
    METHOD_ERRORS_CLEAR,
    METHOD_ERRORS_SHOW,
];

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

impl PanelStore {
    /// Tell about the problems of an opened file. Without a warning the log does not change.
    pub(crate) fn warn_about_file(&mut self, file: String, warnings: Vec<String>) {
        if warnings.is_empty() {
            return;
        }
        self.messages.add_file_warnings(file, warnings);
        self.revision += 1;
    }

    /// The warnings about opened files that no window showed yet.
    pub(crate) fn take_file_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.messages.unread)
    }
}

/// All messages, and the sections that are open for the next message.
pub(super) struct MessageCenter {
    root_section: MessageSectionNode,
    section_stack: Vec<i64>,
    next_section_id: i64,
    last_message: String,
    /// The notes of the opened files that no window showed yet.
    unread: Vec<String>,
    /// The window shows the messages.
    pub(super) open: bool,
}

impl Default for MessageCenter {
    fn default() -> Self {
        Self {
            root_section: MessageSectionNode::default(),
            section_stack: vec![0],
            next_section_id: 1,
            last_message: String::new(),
            unread: Vec::new(),
            open: false,
        }
    }
}

impl MessageCenter {
    /// Put the warnings about an opened file below the name of the file. They go to the top level,
    /// because the section that an add-in opened belongs to its own work.
    fn add_file_warnings(&mut self, file: String, warnings: Vec<String>) {
        let id = self.next_section_id;
        self.next_section_id += 1;
        self.last_message = warnings.last().cloned().unwrap_or_default();
        let unread = warnings.iter().map(|text| format!("{file}: {text}"));
        self.unread.extend(unread);
        let entry = |text| MessageEntry {
            text,
            severity: SEVERITY_WARNING,
        };
        self.root_section.children.push(MessageSectionNode {
            id,
            title: file,
            messages: warnings.into_iter().map(entry).collect(),
            children: Vec::new(),
        });
    }

    pub(super) fn dispatch(&mut self, method: &str, request: &[u8]) -> Option<Reply> {
        Some(match method {
            METHOD_ERRORS_ADD_MESSAGE => self.add_error_message(request),
            METHOD_ERRORS_BEGIN_SECTION => self.begin_section(request),
            METHOD_ERRORS_END_SECTION => self.end_section(request),
            METHOD_ERRORS_CLEAR => self.clear_errors(),
            METHOD_ERRORS_SHOW => {
                self.open = true;
                encode(&OKResult { ok: true })
            }
            _ => return None,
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

    pub(super) fn view(&self) -> ListErrorsResult {
        ListErrorsResult {
            root: self.root_section.to_view(),
            has_errors: self.root_section.has_severity(SEVERITY_ERROR),
            has_warnings: self.root_section.has_severity(SEVERITY_WARNING),
            last_message: self.last_message.clone(),
        }
    }

    fn clear_errors(&mut self) -> Result<Vec<u8>, Error> {
        self.root_section = MessageSectionNode::default();
        self.section_stack = vec![0];
        self.last_message.clear();
        self.unread.clear();
        encode(&OKResult { ok: true })
    }
}
