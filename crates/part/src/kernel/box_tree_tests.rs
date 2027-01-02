// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const SIDE: usize = 40;

fn cube(at: Vec3) -> ItemBox {
    ItemBox {
        low: at,
        high: at.map(|part| part + 1.0),
    }
}

/// Unit boxes that touch: a plate of `SIDE` by `SIDE`, with two layers that are 5 apart.
fn plates() -> Vec<ItemBox> {
    let at = |index: usize| {
        let (layer, place) = (index / (SIDE * SIDE), index % (SIDE * SIDE));
        cube([
            (place % SIDE) as f64,
            (place / SIDE) as f64,
            5.0 * layer as f64,
        ])
    };
    (0..2 * SIDE * SIDE).map(at).collect()
}

fn down(x: f64, y: f64) -> BoxProbe {
    BoxProbe {
        line: [[x, y, 20.0], [0.0, 0.0, -1.0]],
        span: [0.0, f64::INFINITY],
        margin: 1e-7,
    }
}

fn found(tree: &BoxTree, probe: &BoxProbe) -> Vec<usize> {
    let mut found = Vec::new();
    let look = |item| {
        found.push(item);
        Ok(f64::INFINITY)
    };
    tree.visit(probe, look).unwrap();
    found.sort_unstable();
    found
}

#[test]
fn a_line_finds_each_box_that_it_meets_also_on_a_border_and_a_corner() {
    let (boxes, tree) = (plates(), BoxTree::new(plates()));
    for (x, y, count) in [(3.5, 7.5, 2), (4.0, 7.5, 4), (4.0, 8.0, 8), (-1.0, 3.0, 0)] {
        let probe = down(x, y);
        let all = 0..boxes.len();
        let expected: Vec<_> = all
            .filter(|at| boxes[*at].entry(&probe).is_some())
            .collect();
        assert_eq!(found(&tree, &probe), expected);
        assert_eq!(expected.len(), count, "({x}, {y})");
    }
}

#[test]
fn an_inclined_line_finds_the_same_boxes_as_a_test_of_each_box() {
    let (boxes, tree) = (plates(), BoxTree::new(plates()));
    for step in 0..50 {
        let (x, y) = (f64::from(step) * 0.77, f64::from(step * step % 37));
        let direction = [0.48, 0.64, -0.6];
        let probe = BoxProbe {
            line: [[x - 10.0, y - 10.0, 20.0], direction],
            ..down(0.0, 0.0)
        };
        let all = 0..boxes.len();
        let expected: Vec<_> = all
            .filter(|at| boxes[*at].entry(&probe).is_some())
            .collect();
        assert_eq!(found(&tree, &probe), expected);
    }
}

/// The upper layer is the nearer one, thus nobody looks at the lower one.
#[test]
fn a_box_behind_the_nearest_hit_is_not_visited() {
    let tree = BoxTree::new(plates());
    let mut seen = Vec::new();
    let look = |item| {
        seen.push(item);
        Ok(14.0)
    };
    tree.visit(&down(3.5, 7.5), look).unwrap();
    assert_eq!(seen, [SIDE * SIDE + 7 * SIDE + 3]);
}

#[test]
fn a_hidden_part_of_the_line_and_an_empty_tree_find_nothing() {
    let probe = BoxProbe {
        span: [0.0, 13.0],
        ..down(3.5, 7.5)
    };
    assert!(found(&BoxTree::new(plates()), &probe).is_empty());
    assert!(found(&BoxTree::new([]), &down(0.0, 0.0)).is_empty());
}

#[test]
fn an_item_without_a_known_size_is_always_found() {
    let boxes = plates().into_iter().chain([ItemBox::EVERYWHERE]);
    let tree = BoxTree::new(boxes);
    assert_eq!(found(&tree, &down(-9.0, -9.0)), [2 * SIDE * SIDE]);
}

#[test]
fn an_error_of_the_look_stops_the_search() {
    let tree = BoxTree::new(plates());
    let stopped = tree.visit(&down(3.5, 7.5), |_| Err("stop".into()));
    assert_eq!(stopped, Err("stop".to_owned()));
}

#[test]
fn the_nearest_box_and_the_boxes_in_a_box_are_those_of_a_test_of_each_box() {
    let (boxes, tree) = (plates(), BoxTree::new(plates()));
    for step in 0..50 {
        let at = [
            f64::from(step) * 1.7 - 20.0,
            f64::from(step * step % 53),
            f64::from(step % 9),
        ];
        let gaps = boxes
            .iter()
            .enumerate()
            .map(|(item, bounds)| (bounds.gap(at), item));
        let expected = gaps.fold((f64::INFINITY, 0), nearer);
        assert_eq!(tree.nearest(at, |item| boxes[item].gap(at)), Some(expected));
        let wide = ItemBox {
            low: at,
            high: at.map(|part| part + 2.5),
        };
        let all = (0..boxes.len()).filter(|item| boxes[*item].touches(&wide));
        assert_eq!(tree.touching(&wide), all.collect::<Vec<_>>());
    }
    assert_eq!(BoxTree::new([]).nearest([0.0; 3], |_| 0.0), None);
    assert_eq!(tree.nearest([0.0; 3], |_| f64::NAN), None);
    assert!(BoxTree::new([]).touching(&cube([0.0; 3])).is_empty());
}

/// A place far away looks at the boxes of some nodes only.
#[test]
fn the_search_of_the_nearest_box_looks_at_few_boxes() {
    let (boxes, tree) = (plates(), BoxTree::new(plates()));
    let mut count = 0;
    let look = |item: usize| {
        count += 1;
        boxes[item].gap([11.3, 17.6, 60.0])
    };
    let found = tree.nearest([11.3, 17.6, 60.0], look);
    assert_eq!(found.map(|(gap, _)| gap), Some(54.0));
    assert!(count < 40, "{count} of {} boxes", boxes.len());
}

#[test]
fn the_end_of_a_line_is_at_the_last_corner_of_the_boxes() {
    let tree = BoxTree::new([cube([0.0; 3]), cube([10.0, 0.0, 0.0])]);
    let all = ItemBox::around(&tree.items);
    let along_x = tree.farthest_reach([[-5.0, 3.0, 0.0], [1.0, 0.0, 0.0]]);
    assert_eq!(along_x, Ok(Some(all.high[0] + 5.0)));
    let back = tree.farthest_reach([[-5.0, 3.0, 0.0], [-1.0, 0.0, 0.0]]);
    assert_eq!(back, Ok(Some(-5.0 - all.low[0])));
    assert_eq!(
        BoxTree::new([]).farthest_reach([[0.0; 3], [1.0, 0.0, 0.0]]),
        Ok(None)
    );
    let unknown = BoxTree::new([ItemBox::EVERYWHERE]);
    assert!(unknown.farthest_reach([[0.0; 3], [1.0, 0.0, 0.0]]).is_err());
}
