// SPDX-License-Identifier: GPL-2.0-only
//! Wire-contract conversion of a complete B-rep body (`brep.toDefinition`).

use super::face_wire::{bspline_2d_to_wire, curve_to_wire, loop_to_wire, surface_to_wire};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepEdgeModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepVertexModel,
    BrepWireModel,
};
use oblikovati_api::types::{
    BrepBodyDefinition, BrepEdgeDef, BrepFaceDef, BrepLumpDef, BrepShellDef, BrepVertexDef,
    BrepWireDef, Point,
};

pub(crate) fn body_to_wire(src: &BrepBodyModel) -> BrepBodyDefinition {
    BrepBodyDefinition {
        solid: src.solid,
        vertices: (!src.vertices.is_empty())
            .then(|| src.vertices.iter().map(vertex_to_wire).collect()),
        edges: (!src.edges.is_empty()).then(|| src.edges.iter().map(edge_to_wire).collect()),
        faces: (!src.faces.is_empty()).then(|| src.faces.iter().map(face_to_wire).collect()),
        lumps: (!src.lumps.is_empty()).then(|| src.lumps.iter().map(lump_to_wire).collect()),
    }
}

fn vertex_to_wire(v: &BrepVertexModel) -> BrepVertexDef {
    BrepVertexDef {
        position: Some(v.position.to_vec()),
        associative_id: i64::from(v.associative_id),
    }
}

fn edge_to_wire(e: &BrepEdgeModel) -> BrepEdgeDef {
    BrepEdgeDef {
        curve: curve_to_wire(&e.curve),
        start_vertex: i64::from(e.start_vertex),
        end_vertex: i64::from(e.end_vertex),
        associative_id: i64::from(e.associative_id),
    }
}

fn face_to_wire(f: &BrepFaceModel) -> BrepFaceDef {
    BrepFaceDef {
        surface: surface_to_wire(&f.surface),
        param_reversed: f.param_reversed,
        loops: (!f.loops.is_empty()).then(|| f.loops.iter().map(loop_to_wire).collect()),
        curves_on_surface: (!f.curves_on_surface.is_empty())
            .then(|| f.curves_on_surface.iter().map(bspline_2d_to_wire).collect()),
        associative_id: i64::from(f.associative_id),
    }
}

fn lump_to_wire(l: &BrepLumpModel) -> BrepLumpDef {
    BrepLumpDef {
        shells: (!l.shells.is_empty()).then(|| l.shells.iter().map(shell_to_wire).collect()),
        wires: (!l.wires.is_empty()).then(|| l.wires.iter().map(wire_to_wire).collect()),
    }
}

fn shell_to_wire(s: &BrepShellModel) -> BrepShellDef {
    BrepShellDef {
        faces: Some(s.faces.iter().copied().map(i64::from).collect()),
    }
}

fn wire_to_wire(w: &BrepWireModel) -> BrepWireDef {
    BrepWireDef {
        edges: Some(w.edges.iter().copied().map(i64::from).collect()),
    }
}
