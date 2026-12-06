// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::primitive_plane;

fn test_patch() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap()
}

#[test]
fn shader_inheritance_and_frontmost_pick() {
    let mut engine = SurfacingPickEngine::default();
    engine.group_shaders.insert("grp".into(), "Chrome".into());
    let mut s1 = SurfacingSceneObject::surface("s1", test_patch());
    s1.group = Some("grp".into());
    s1.depth = 5.0;
    let mut s2 = SurfacingSceneObject::surface("s2", test_patch());
    s2.shader = Some("Chrome".into());
    s2.depth = 20.0;
    engine.add_object(s1);
    engine.add_object(s2);

    engine.pick_by_shader("Chrome");
    assert_eq!(engine.picked_objects.len(), 2);
    engine.pick_visible_frontmost();
    assert_eq!(engine.picked_objects.len(), 1);
    assert!(engine.picked_objects.contains("s1"));
}

#[test]
fn grow_and_shrink_cv_selection_periodic() {
    let mut initial = BTreeSet::new();
    initial.insert((0, 2));
    let grown = grow_cv_selection(&initial, (6, 5), true);
    assert!(grown.contains(&(5, 2)));
    assert!(grown.contains(&(1, 2)));
    let mut block = BTreeSet::new();
    for u in 1..=3 {
        for v in 1..=3 {
            block.insert((u, v));
        }
    }
    let shrunk = shrink_cv_selection(&block);
    assert_eq!(shrunk.len(), 1);
    assert!(shrunk.contains(&(2, 2)));
}
