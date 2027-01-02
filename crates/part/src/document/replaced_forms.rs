// SPDX-License-Identifier: GPL-2.0-only
//! The forms of an opened file that got a new shape (#4405).
use super::PartDocument;

/// A form from before #4405. Its body is now the smooth surface of its cage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplacedForm {
    name: String,
    /// The file of the form, when another part derives from it.
    source: Option<String>,
}

impl ReplacedForm {
    pub(crate) const fn new(name: String) -> Self {
        Self { name, source: None }
    }

    /// What the user must know about the form.
    ///
    /// # Example
    /// ```no_run
    /// # fn show(part: &oblikovati_part::PartDocument) {
    /// for form in part.replaced_forms() {
    ///     println!("{}", form.message());
    /// }
    /// # }
    /// ```
    pub fn message(&self) -> String {
        let of_file = self.source.as_ref();
        let of_file = of_file.map_or_else(String::new, |file| format!(" of {file}"));
        format!(
            "The freeform shape {}{of_file} is from an older version. Its shape is different now: \
             it is the smooth surface of its control cage. Later features can lose their \
             references to its faces and edges.",
            self.name
        )
    }
}

impl PartDocument {
    /// The forms of the opened file that got a new shape. A saved file has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.replaced_forms().is_empty());
    /// ```
    pub fn replaced_forms(&self) -> &[ReplacedForm] {
        &self.extras.replaced_forms
    }

    /// Keep the forms of a part that this part derives from, with the name of its file.
    /// A source that is read again takes the place of its earlier forms.
    pub(super) fn note_replaced_forms_of(&mut self, source: &str, part: &Self) {
        let replaced = &mut self.extras.replaced_forms;
        replaced.retain(|form| form.source.as_deref() != Some(source));
        let forms = part.replaced_forms().iter().cloned();
        let forms = forms.map(|form| ReplacedForm {
            source: form.source.or_else(|| Some(source.to_owned())),
            ..form
        });
        self.extras.replaced_forms.extend(forms);
    }
}

#[cfg(test)]
#[path = "replaced_forms_tests.rs"]
mod tests;
