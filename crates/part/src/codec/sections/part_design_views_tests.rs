// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::DOCUMENT_DRAWING;

#[test]
fn migrate_and_round_trip_part_views() {
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part");
    assert!(package.with_part_design_views(None).is_ok());
    let package = package
        .with_design_views(&["Front".into(), "Review".into()])
        .unwrap();
    let views = package
        .restore_part_design_views(&mut RecipeIdAllocator::default())
        .unwrap()
        .unwrap();
    assert_eq!(views.list().last().unwrap().name(), "Review");
    let stored = package.with_part_design_views(Some(&views)).unwrap();
    assert!(stored.with_part_design_views(None).is_err());
    assert!(!stored.root().contains_key("designViews"));
    assert_eq!(
        stored
            .restore_part_design_views(&mut RecipeIdAllocator::default())
            .unwrap(),
        Some(views)
    );
    super::validation::validate_root(stored.root()).unwrap();
}

#[test]
fn reject_bad_recipes_and_nonpart_recipes() {
    let mut part = DocumentPackage::empty(DOCUMENT_PART, "Part");
    part.root_mut().insert(SECTION.into(), Value::from(2));
    assert!(
        part.restore_part_design_views(&mut RecipeIdAllocator::default())
            .is_err()
    );
    let mut drawing = DocumentPackage::empty(DOCUMENT_DRAWING, "Drawing");
    assert!(
        drawing
            .restore_part_design_views(&mut RecipeIdAllocator::default())
            .unwrap()
            .is_none()
    );
    assert!(
        drawing
            .with_part_design_views(Some(&PartDesignViews::default()))
            .is_err()
    );
    drawing.root_mut().insert(SECTION.into(), Value::Null);
    assert!(
        drawing
            .restore_part_design_views(&mut RecipeIdAllocator::default())
            .is_err()
    );
    assert!(drawing.with_part_design_views(None).is_err());
}

#[test]
fn rejects_competing_or_duplicate_legacy_names() {
    let part = DocumentPackage::empty(DOCUMENT_PART, "Part");
    let duplicate = part
        .with_design_views(&["Review".into(), "Review".into()])
        .unwrap();
    assert!(
        duplicate
            .restore_part_design_views(&mut RecipeIdAllocator::default())
            .is_err()
    );
    let stored = part
        .with_part_design_views(Some(&PartDesignViews::default()))
        .unwrap();
    let competing = stored.with_design_views(&["Review".into()]).unwrap();
    assert!(
        competing
            .restore_part_design_views(&mut RecipeIdAllocator::default())
            .is_err()
    );
}

#[test]
fn migrated_names_reserve_ids_above_the_existing_high_water() {
    let part = DocumentPackage::empty(DOCUMENT_PART, "Part")
        .with_design_views(&["Review".into()])
        .unwrap();
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let views = part.restore_part_design_views(&mut ids).unwrap().unwrap();
    assert_eq!(views.list().last().unwrap().id(), 101);
    assert_eq!(ids.high_water(), 101);
}
