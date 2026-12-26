// SPDX-License-Identifier: GPL-2.0-only
//! What the text of a selected item means. The browser, the view, and the API share these texts;
//! this module reads them once, thus no other place has to compare the start of a text.

use oblikovati_api::types::*;
use oblikovati_command_core::OriginItem;

/// The meaning of one selected item.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ModelItem<'a> {
    /// `origin/plane/xy`, of the document itself.
    Origin(OriginItem),
    /// `plane/4`, a work feature by its API name.
    WorkFeature(WorkFeatureKind, u64),
    /// `feature:4`, a row of the browser.
    FeatureRow(u64),
    /// `sketch:4`, a row of the browser.
    SketchRow(u64),
    /// `face:<key>` of the part itself.
    Geometry(Geometry<'a>),
    /// `occurrence/2/5` and the item of that component, when the text has one.
    Component(Vec<u64>, Option<ComponentItem<'a>>),
    /// A text that this list does not have, such as a profile of a sketch.
    Other(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WorkFeatureKind {
    Plane,
    Axis,
    Point,
}

/// One part of a boundary, with the reference key that its part gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Geometry<'a> {
    pub(super) kind: GeometryKind,
    pub(super) key: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GeometryKind {
    Face,
    Edge,
    Vertex,
    Body,
}

/// An item inside a placed component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ComponentItem<'a> {
    Origin(OriginItem),
    Geometry(Geometry<'a>),
    Other(&'a str),
}

impl<'a> ModelItem<'a> {
    /// Read the text of an item.
    /// Example: `ModelItem::of("occurrence/2/face:0a").component_path()` is `Some([2])`.
    pub(super) fn of(text: &'a str) -> Self {
        if let Some(item) = origin_item(text) {
            return Self::Origin(item);
        }
        if let Some(geometry) = Geometry::of(text) {
            return Self::Geometry(geometry);
        }
        let component = text.strip_prefix("occurrence/").and_then(component);
        component
            .or_else(|| numbered(text))
            .unwrap_or(Self::Other(text))
    }

    /// The occurrence numbers of a component or of an item inside it.
    pub(super) fn component_path(&self) -> Option<&[u64]> {
        match self {
            Self::Component(path, _) => Some(path),
            _ => None,
        }
    }

    /// The number of a component that is directly in the assembly, when it is the item itself.
    pub(super) fn whole_component(&self) -> Option<u64> {
        match self {
            Self::Component(path, None) => {
                <[u64; 1]>::try_from(path.as_slice()).ok().map(|[id]| id)
            }
            _ => None,
        }
    }

    /// The face, edge, vertex, or body, of the part itself or of a component.
    pub(super) fn geometry(&self) -> Option<Geometry<'a>> {
        match self {
            Self::Geometry(geometry)
            | Self::Component(_, Some(ComponentItem::Geometry(geometry))) => Some(*geometry),
            _ => None,
        }
    }

    /// A face of the part itself. A face of a component is not one.
    pub(super) fn is_own_face(&self) -> bool {
        matches!(self, Self::Geometry(it) if it.kind == GeometryKind::Face)
    }

    /// The kind of an origin item or of a work feature; an origin item has the same three kinds.
    pub(super) fn datum_kind(&self) -> Option<WorkFeatureKind> {
        match self {
            Self::Origin(item) => Some(WorkFeatureKind::of_origin(*item)),
            Self::WorkFeature(kind, _) => Some(*kind),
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
    pub(super) const fn label(self) -> &'static str {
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

impl<'a> Geometry<'a> {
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

/// The text of an origin item in a selection and in a request.
/// Example: `origin_reference(OriginItem::XAxis)` is `"origin/axis/x"`.
pub(super) const fn origin_reference(item: OriginItem) -> &'static str {
    match item {
        OriginItem::YzPlane => WORK_REF_YZ_PLANE,
        OriginItem::XzPlane => WORK_REF_XZ_PLANE,
        OriginItem::XyPlane => WORK_REF_XY_PLANE,
        OriginItem::XAxis => WORK_REF_X_AXIS,
        OriginItem::YAxis => WORK_REF_Y_AXIS,
        OriginItem::ZAxis => WORK_REF_Z_AXIS,
        OriginItem::CenterPoint => WORK_REF_CENTER,
    }
}

fn origin_item(text: &str) -> Option<OriginItem> {
    let mut items = OriginItem::ALL.into_iter();
    items.find(|item| origin_reference(*item) == text)
}

/// Read what follows `occurrence/`: numbers, and then an item of the last component.
fn component(text: &str) -> Option<ModelItem<'_>> {
    let mut path = Vec::new();
    let mut rest = Some(text);
    while let Some(text) = rest {
        let (step, tail) = match text.split_once('/') {
            Some((step, tail)) => (step, Some(tail)),
            None => (text, None),
        };
        let Ok(step) = step.parse() else { break };
        path.push(step);
        rest = tail;
    }
    (!path.is_empty()).then(|| ModelItem::Component(path, rest.map(inside_component)))
}

fn inside_component(text: &str) -> ComponentItem<'_> {
    let origin = origin_item(text).map(ComponentItem::Origin);
    let geometry = || Geometry::of(text).map(ComponentItem::Geometry);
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
