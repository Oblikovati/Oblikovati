// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn constant_folding_collapses_only_successful_subtrees() {
    let units = UnitsOfMeasure::default();
    let constant = Expression::parse("2 * (3 + 4)", &units).unwrap();
    assert!(matches!(
        constant.nodes[constant.root],
        Node::Literal(Quantity { value: 14.0, .. })
    ));
    let invalid = Expression::parse("1 / 0", &units).unwrap();
    assert!(matches!(invalid.nodes[invalid.root], Node::Binary(..)));
    let dynamic = Expression::parse("width * (3 + 4)", &units).unwrap();
    let Node::Binary(_, _, right) = dynamic.nodes[dynamic.root] else {
        panic!("expected a dynamic product")
    };
    assert!(matches!(
        dynamic.nodes[right],
        Node::Literal(Quantity { value: 7.0, .. })
    ));
}
