// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::{Dimension, Quantity};

#[test]
fn evaluation_health_is_not_an_authored_recipe_change() {
    let mut before = ParameterCollection::new(UnitsOfMeasure::default());
    before
        .insert_expression(1, "value", USER_PARAM, "2")
        .unwrap();
    before
        .restore_derived_table(1, "part.obk", &["absent".into()], false)
        .unwrap();
    let mut after = before.clone();
    after.records.get_mut(&1).unwrap().state.health = ParameterHealth::Failed(
        ParameterFailure::NonFinite(Quantity::new(f64::NAN, Dimension::Unitless)),
    );
    after.derived_tables[0].health = DerivedTableHealth::Unavailable;
    assert!(before.same_recipe(&after));
    assert!(after.same_recipe(&before));
    assert!(!before.same_evaluated_state(&after));
    assert!(before.same_evaluated_state(&before.clone()));
}
