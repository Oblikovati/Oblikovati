// SPDX-License-Identifier: GPL-2.0-only
//! The bytes of a file that a document keeps, thus the file on the disk can go away.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{fmt, sync::Arc};

/// The bytes of an imported file. A clone shares them, because each undo step has the recipe.
///
/// # Example
/// ```
/// use oblikovati_storage::EmbeddedFile;
/// let file = EmbeddedFile::from(b"solid".to_vec());
/// assert_eq!(serde_yaml_ng::to_string(&file).unwrap(), "c29saWQ=\n");
/// ```
#[derive(Clone, Eq)]
pub struct EmbeddedFile(Arc<[u8]>);

impl EmbeddedFile {
    /// The content of the file, as it was on the disk at the import.
    ///
    /// # Example
    /// ```
    /// let file = oblikovati_storage::EmbeddedFile::from(b"solid".to_vec());
    /// assert_eq!(file.bytes(), b"solid");
    /// ```
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl From<Vec<u8>> for EmbeddedFile {
    fn from(bytes: Vec<u8>) -> Self {
        Self(bytes.into())
    }
}

/// The replay compares recipes often, and nearly always a file with itself.
impl PartialEq for EmbeddedFile {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

/// A failed comparison must not print megabytes.
impl fmt::Debug for EmbeddedFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "EmbeddedFile({} bytes)", self.0.len())
    }
}

impl Serialize for EmbeddedFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for EmbeddedFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = STANDARD.decode(&text).map_err(|cause| {
            let length = text.len();
            D::Error::custom(format!(
                "embedded file of {length} characters: expected base64: {cause}"
            ))
        })?;
        Ok(Self::from(bytes))
    }
}
