// SPDX-License-Identifier: GPL-2.0-only
//! What a locator follows, as text: a file and the window use the same spelling (#4405).

use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// The geometry that one end of a locator follows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub(crate) enum LocatorAnchor {
    /// A vertex with its reference key.
    Vertex(String),
    /// A part (0 to 1) of the range of an edge.
    OnEdge(String, f64),
    /// Parts (0 to 1) of the two ranges of a face.
    OnFace(String, [f64; 2]),
    Edge(String),
    Face(String),
    /// A full mesh.
    Body(String),
    /// A work feature such as `point/6` or `origin/point/center`.
    Work(String),
}

impl fmt::Display for LocatorAnchor {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vertex(key) => write!(out, "vertex:{key}"),
            Self::OnEdge(key, part) => write!(out, "edge:{key}@{part}"),
            Self::OnFace(key, [u, v]) => write!(out, "face:{key}@{u},{v}"),
            Self::Edge(key) => write!(out, "edge:{key}"),
            Self::Face(key) => write!(out, "face:{key}"),
            Self::Body(key) => write!(out, "body:{key}"),
            Self::Work(item) => out.write_str(item),
        }
    }
}

impl FromStr for LocatorAnchor {
    type Err = DomainError;

    fn from_str(source: &str) -> Result<Self, DomainError> {
        read(source).ok_or_else(|| DomainError::Validation {
            subject: format!("locator anchor {source:?}"),
            expected:
                "vertex:<key>, edge:<key>[@part], face:<key>[@u,v], body:<key>, or a work feature"
                    .into(),
        })
    }
}

impl TryFrom<String> for LocatorAnchor {
    type Error = DomainError;

    fn try_from(source: String) -> Result<Self, DomainError> {
        source.parse()
    }
}

impl From<LocatorAnchor> for String {
    fn from(anchor: LocatorAnchor) -> Self {
        anchor.to_string()
    }
}

fn read(source: &str) -> Option<LocatorAnchor> {
    let Some((kind, rest)) = source.split_once(':') else {
        return source
            .contains('/')
            .then(|| LocatorAnchor::Work(source.into()));
    };
    let (key, place) = match rest.split_once('@') {
        Some((key, place)) => (key, Some(place)),
        None => (rest, None),
    };
    if key.is_empty() {
        return None;
    }
    read_geometry(kind, key.to_owned(), place)
}

fn read_geometry(kind: &str, key: String, place: Option<&str>) -> Option<LocatorAnchor> {
    match (kind, place) {
        ("vertex", None) => Some(LocatorAnchor::Vertex(key)),
        ("edge", None) => Some(LocatorAnchor::Edge(key)),
        ("face", None) => Some(LocatorAnchor::Face(key)),
        ("body", None) => Some(LocatorAnchor::Body(key)),
        ("edge", Some(part)) => Some(LocatorAnchor::OnEdge(key, read_part(part)?)),
        ("face", Some(parts)) => {
            let (u, v) = parts.split_once(',')?;
            Some(LocatorAnchor::OnFace(key, [read_part(u)?, read_part(v)?]))
        }
        _ => None,
    }
}

fn read_part(source: &str) -> Option<f64> {
    let part = source.parse::<f64>().ok()?;
    (0.0..=1.0).contains(&part).then_some(part)
}

impl LocatorAnchor {
    /// The full edge or face of a place on it.
    pub(super) fn whole(self) -> Self {
        match self {
            Self::OnEdge(key, _) => Self::Edge(key),
            Self::OnFace(key, _) => Self::Face(key),
            other => other,
        }
    }

    /// The name of an end that is on geometry, for the list of the locators in the browser.
    pub(super) fn point_name(&self) -> &'static str {
        match self {
            Self::Vertex(_) | Self::Work(_) => "Point Locator",
            Self::OnEdge(..) | Self::Edge(_) => "Point-on-Curve Locator",
            Self::OnFace(..) | Self::Face(_) | Self::Body(_) => "Point-on-Surface Locator",
        }
    }
}
