// SPDX-License-Identifier: GPL-2.0-only
//! What the text of a selected item means. The browser, the view, and the API share these texts;
//! this module reads them, thus no other crate has to compare the start of a text.

use crate::OriginItem;
use oblikovati_api::types::*;

/// The meaning of one selected item.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelItem<'a> {
    /// `origin/plane/xy`, of the document itself.
    Origin(OriginItem),
    /// `plane/4`, a work feature by its API name.
    WorkFeature(WorkFeatureKind, u64),
    /// `feature:4`, a row of the browser.
    FeatureRow(u64),
    /// `sketch:4`, a row of the browser.
    SketchRow(u64),
    /// `face:<key>` of the part itself.
    Geometry(ItemGeometry<'a>),
    /// `occurrence/2/5` and the item of that component, when the text has one.
    Component(Vec<u64>, Option<ComponentItem<'a>>),
    /// A text that this list does not have, such as a profile of a sketch.
    Other(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkFeatureKind {
    Plane,
    Axis,
    Point,
}

/// One part of a boundary, with the reference key that its part gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemGeometry<'a> {
    pub kind: GeometryKind,
    pub key: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind {
    Face,
    Edge,
    Vertex,
    Body,
}

/// An item inside a placed component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentItem<'a> {
    Origin(OriginItem),
    Geometry(ItemGeometry<'a>),
    Other(&'a str),
}

impl<'a> ModelItem<'a> {
    /// The start of the text of each component.
    pub const COMPONENT_PREFIX: &'static str = "occurrence/";

    /// The occurrence numbers of an item, and the text of its part in the component when it has one.
    ///
    /// ```
    /// use oblikovati_command_core::ModelItem;
    /// assert_eq!(ModelItem::component_parts("occurrence/2/5/body/0"), Some((vec![2, 5], Some("body/0"))));
    /// assert_eq!(ModelItem::component_parts("face:0a"), None);
    /// ```
    pub fn component_parts(text: &'a str) -> Option<(Vec<u64>, Option<&'a str>)> {
        let mut path = Vec::new();
        let mut rest = text.strip_prefix(Self::COMPONENT_PREFIX);
        while let Some(text) = rest {
            let (step, tail) = match text.split_once('/') {
                Some((step, tail)) => (step, Some(tail)),
                None => (text, None),
            };
            let Ok(step) = step.parse() else { break };
            path.push(step);
            rest = tail;
        }
        (!path.is_empty()).then_some((path, rest))
    }

    /// Read the text of an item.
    ///
    /// ```
    /// use oblikovati_command_core::ModelItem;
    /// let item = ModelItem::of("occurrence/2/face:0a");
    /// assert_eq!(item.component_path(), Some(&[2][..]));
    /// ```
    pub fn of(text: &'a str) -> Self {
        if let Some(item) = origin_item(text) {
            return Self::Origin(item);
        }
        if let Some(geometry) = ItemGeometry::of(text) {
            return Self::Geometry(geometry);
        }
        let component = Self::component_parts(text);
        component
            .map(|(path, rest)| Self::Component(path, rest.map(inside_component)))
            .or_else(|| numbered(text))
            .unwrap_or(Self::Other(text))
    }

    /// The occurrence numbers of a component or of an item inside it.
    /// Example: `ModelItem::of("occurrence/2/5").component_path()` is `Some([2, 5])`.
    pub fn component_path(&self) -> Option<&[u64]> {
        match self {
            Self::Component(path, _) => Some(path),
            _ => None,
        }
    }

    /// The number of a component that is directly in the assembly, when it is the item itself.
    /// Example: `ModelItem::of("occurrence/2").whole_component()` is `Some(2)`.
    pub fn whole_component(&self) -> Option<u64> {
        match self {
            Self::Component(path, None) => {
                <[u64; 1]>::try_from(path.as_slice()).ok().map(|[id]| id)
            }
            _ => None,
        }
    }

    /// The face, edge, vertex, or body, of the part itself or of a component.
    /// Example: `ModelItem::of("edge:0b").geometry()` has the key `0b`.
    pub fn geometry(&self) -> Option<ItemGeometry<'a>> {
        match self {
            Self::Geometry(geometry)
            | Self::Component(_, Some(ComponentItem::Geometry(geometry))) => Some(*geometry),
            _ => None,
        }
    }

    /// A face of the part itself. A face of a component is not one.
    /// Example: `ModelItem::of("face:0a").is_own_face()` is `true`.
    #[must_use]
    pub fn is_own_face(&self) -> bool {
        matches!(self, Self::Geometry(it) if it.kind == GeometryKind::Face)
    }

    /// The kind of an origin item, of an item of a coordinate system, or of a work feature.
    /// Example: `ModelItem::of("axis/3").datum_kind()` is `Some(WorkFeatureKind::Axis)`.
    pub fn datum_kind(&self) -> Option<WorkFeatureKind> {
        match self {
            Self::Origin(item) => Some(WorkFeatureKind::of_origin(*item)),
            Self::WorkFeature(kind, _) => Some(*kind),
            Self::Other(text) => ucs_item(text).map(WorkFeatureKind::of_origin),
            _ => None,
        }
    }
}

impl WorkFeatureKind {
    const ALL: [(&'static str, Self); 3] = [
        ("plane", Self::Plane),
        ("axis", Self::Axis),
        ("point", Self::Point),
    ];

    /// The words of the user interface; example: `WorkFeatureKind::Axis.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Plane => "Work Plane",
            Self::Axis => "Work Axis",
            Self::Point => "Work Point",
        }
    }

    const fn of_origin(item: OriginItem) -> Self {
        match item {
            OriginItem::YzPlane | OriginItem::XzPlane | OriginItem::XyPlane => Self::Plane,
            OriginItem::XAxis | OriginItem::YAxis | OriginItem::ZAxis => Self::Axis,
            OriginItem::CenterPoint => Self::Point,
        }
    }
}

impl<'a> ItemGeometry<'a> {
    fn of(text: &'a str) -> Option<Self> {
        let (kind, key) = text.split_once(':')?;
        let kind = match kind {
            "face" => GeometryKind::Face,
            "edge" => GeometryKind::Edge,
            "vertex" => GeometryKind::Vertex,
            "body" => GeometryKind::Body,
            _ => return None,
        };
        Some(Self { kind, key })
    }
}

impl OriginItem {
    /// The text of an origin item in a selection and in a request.
    /// Example: `OriginItem::XAxis.reference()` is `"origin/axis/x"`.
    pub const fn reference(self) -> &'static str {
        match self {
            OriginItem::YzPlane => WORK_REF_YZ_PLANE,
            OriginItem::XzPlane => WORK_REF_XZ_PLANE,
            OriginItem::XyPlane => WORK_REF_XY_PLANE,
            OriginItem::XAxis => WORK_REF_X_AXIS,
            OriginItem::YAxis => WORK_REF_Y_AXIS,
            OriginItem::ZAxis => WORK_REF_Z_AXIS,
            OriginItem::CenterPoint => WORK_REF_CENTER,
        }
    }
}

fn origin_item(text: &str) -> Option<OriginItem> {
    let mut items = OriginItem::ALL.into_iter();
    items.find(|item| item.reference() == text)
}

/// The items of a coordinate system have the names of the origin items: `ucs/7/plane/xy`.
fn ucs_item(text: &str) -> Option<OriginItem> {
    let (number, own) = text.strip_prefix("ucs/")?.split_once('/')?;
    let _: u64 = number.parse().ok()?;
    let mut items = OriginItem::ALL.into_iter();
    items.find(|item| item.reference().strip_prefix("origin/") == Some(own))
}

fn inside_component(text: &str) -> ComponentItem<'_> {
    let origin = origin_item(text).map(ComponentItem::Origin);
    let geometry = || ItemGeometry::of(text).map(ComponentItem::Geometry);
    origin
        .or_else(geometry)
        .unwrap_or(ComponentItem::Other(text))
}

/// A kind and a number, such as `plane/4` or `feature:4`.
fn numbered(text: &str) -> Option<ModelItem<'_>> {
    let row = |prefix: &str| text.strip_prefix(prefix)?.parse().ok();
    let rows = row("feature:").map(ModelItem::FeatureRow);
    let rows = rows.or_else(|| row("sketch:").map(ModelItem::SketchRow));
    rows.or_else(|| {
        let (word, number) = text.split_once('/')?;
        let (_, kind) = WorkFeatureKind::ALL
            .into_iter()
            .find(|(name, _)| *name == word)?;
        Some(ModelItem::WorkFeature(kind, number.parse().ok()?))
    })
}
