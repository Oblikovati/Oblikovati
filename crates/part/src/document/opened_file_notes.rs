// SPDX-License-Identifier: GPL-2.0-only
//! What the user must know about an opened file: the forms that got a new shape, and the values that
//! could not be read (#4405).
use super::PartDocument;

/// The largest number of letters of a damaged text in a message.
const SHOWN_LETTERS: usize = 60;

/// A note about an opened file. The file does not keep it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedFileNote(Note);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Note {
    /// A form from before #4405. Its body is now the smooth surface of its cage.
    ReplacedForm {
        name: String,
        /// The file of the form, when another part derives from it.
        source: Option<String>,
    },
    /// A value that stays empty, because its text is damaged.
    UnreadValue {
        value: &'static str,
        text: String,
        cause: String,
    },
}

impl OpenedFileNote {
    pub(crate) const fn replaced_form(name: String) -> Self {
        Self(Note::ReplacedForm { name, source: None })
    }

    pub(crate) const fn unread_value(value: &'static str, text: String, cause: String) -> Self {
        Self(Note::UnreadValue { value, text, cause })
    }

    /// What the user must know.
    ///
    /// # Example
    /// ```no_run
    /// # fn show(part: &oblikovati_part::PartDocument) {
    /// for note in part.opened_file_notes() {
    ///     println!("{}", note.message());
    /// }
    /// # }
    /// ```
    pub fn message(&self) -> String {
        match &self.0 {
            Note::ReplacedForm { name, source } => form_message(name, source.as_deref()),
            Note::UnreadValue { value, text, cause } => value_message(value, text, cause),
        }
    }

    /// The note for a part that derives from the file `file`. The values of that file are not in the
    /// derived part, thus only a form gives a note.
    fn for_derived_part(&self, file: &str) -> Option<Self> {
        let Note::ReplacedForm { name, source } = &self.0 else {
            return None;
        };
        Some(Self(Note::ReplacedForm {
            name: name.clone(),
            source: source.clone().or_else(|| Some(file.to_owned())),
        }))
    }

    fn is_from(&self, file: &str) -> bool {
        matches!(&self.0, Note::ReplacedForm { source: Some(source), .. } if source == file)
    }
}

fn form_message(name: &str, source: Option<&str>) -> String {
    let of_file = source.map_or_else(String::new, |file| format!(" of {file}"));
    format!(
        "The freeform shape {name}{of_file} is from an older version. Its shape is different now: \
         it is the smooth surface of its control cage. Later features can lose their references to \
         its faces and edges."
    )
}

fn value_message(value: &str, text: &str, cause: &str) -> String {
    let mut shown: String = text.chars().take(SHOWN_LETTERS).collect();
    if shown.len() < text.len() {
        shown.push_str("...");
    }
    format!(
        "The {value} could not be read and are empty now: {cause}. The file keeps the damaged text \
         {shown:?} until you change the {value}."
    )
}

impl PartDocument {
    /// What the user must know about the opened file. A new part has no note.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.opened_file_notes().is_empty());
    /// ```
    pub fn opened_file_notes(&self) -> &[OpenedFileNote] {
        &self.extras.opened_file_notes
    }

    /// Keep the notes of a part that this part derives from, with the name of its file.
    /// A source that is read again takes the place of its earlier notes.
    pub(super) fn keep_notes_of(&mut self, source: &str, part: &Self) {
        let own = &mut self.extras.opened_file_notes;
        own.retain(|note| !note.is_from(source));
        let notes = part.opened_file_notes().iter();
        own.extend(notes.filter_map(|note| note.for_derived_part(source)));
    }
}

#[cfg(test)]
#[path = "opened_file_notes_tests.rs"]
mod tests;
