// SPDX-License-Identifier: GPL-2.0-only
//! The curves that the cuts make.
use super::{
    super::{
        cut_places::{CutPlaces, Cutters},
        test_curves::*,
    },
    CurveDivision, CutOutput, KeptPieces, divide_curve,
};
use crate::surfacing::{curve_tools::build_rational_arc, curves::NurbsCurve3D};

fn divided(
    source: &NurbsCurve3D,
    fractions: &[f64],
    output: CutOutput,
) -> Result<Vec<NurbsCurve3D>, String> {
    let places = CutPlaces::Fractions {
        fractions: fractions.to_vec(),
    };
    let cutters = Cutters {
        curves: &[],
        plane: None,
    };
    divide_curve(source, &cutters, &CurveDivision { places, output })
}

#[test]
fn the_pieces_follow_one_another_on_the_source() {
    let pieces = divided(&bow(), &[0.25, 0.5, 0.75], CutOutput::Pieces).expect("pieces");
    assert_eq!(pieces.len(), 4);
    for (index, piece) in pieces.iter().enumerate() {
        assert_at(ends(piece)[0], bow().eval(index as f64 / 4.0));
        assert_at(ends(piece)[1], bow().eval((index + 1) as f64 / 4.0));
    }
}

#[test]
fn a_closed_curve_has_one_piece_for_each_cut() {
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let circle = build_rational_arc([0.0; 3], x, y, 1.0, std::f64::consts::TAU).expect("circle");
    let pieces = divided(&circle, &[0.25, 0.75], CutOutput::Pieces).expect("pieces");
    assert_eq!(pieces.len(), 2);
    assert_at(ends(&pieces[0])[0], [0.0, 1.0, 0.0]);
    assert_at(ends(&pieces[0])[1], [0.0, -1.0, 0.0]);
    let opened = divided(&circle, &[0.5], CutOutput::Pieces).expect("one cut");
    assert_eq!(opened.len(), 1);
    assert_at(opened[0].eval(opened[0].domain().0), [-1.0, 0.0, 0.0]);
}

#[test]
fn a_slice_makes_a_curve_through_its_cuts() {
    let degree = |fractions: &[f64]| {
        let made = divided(&bow(), fractions, CutOutput::Curve).expect("slice");
        assert_at(ends(&made[0])[0], bow().eval(fractions[0]));
        made[0].degree
    };
    assert_eq!(degree(&[0.2, 0.8]), 1);
    assert_eq!(degree(&[0.1, 0.3, 0.5, 0.7, 0.9]), 3);
    assert!(divided(&bow(), &[0.5], CutOutput::Curve).is_err());
}

#[test]
fn edit_points_do_not_change_the_form() {
    let made = divided(&bow(), &[0.5], CutOutput::EditPoints).expect("edit points");
    assert_eq!(made[0].control_points.len(), 5);
    assert_at(made[0].eval(0.3), bow().eval(0.3));
    let again = divided(&made[0], &[0.5], CutOutput::EditPoints).expect("edit points");
    assert_eq!(again[0].control_points.len(), 5);
}

#[test]
fn a_trim_keeps_the_selected_pieces() {
    let kept = |pieces| divided(&bow(), &[0.25, 0.5, 0.75], CutOutput::Kept { pieces });
    let starts = |pieces| {
        let made = kept(pieces).expect("kept");
        made.iter().map(|piece| ends(piece)[0]).collect::<Vec<_>>()
    };
    assert_at(starts(KeptPieces::First)[0], bow().eval(0.0));
    assert_at(starts(KeptPieces::Last)[0], bow().eval(0.75));
    let two = starts(KeptPieces::Listed(vec![3, 1]));
    assert_eq!(two.len(), 2);
    assert_at(two[0], bow().eval(0.25));
    for wrong in [vec![], vec![4]] {
        let said = kept(KeptPieces::Listed(wrong)).expect_err("refused");
        assert!(said.contains("0 to 3"), "{said}");
    }
}
