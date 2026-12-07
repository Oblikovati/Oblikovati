Feature: Solid Model Parametric Extrude and Edit
  Black-box verification of real Martensite B-Rep extrusion, physical properties,
  feature editing, persistent reference keys, and transactional undo/redo.

  Scenario: Extrude a rectangular profile, edit depth, and verify undo/redo volume
    Given Oblikovati is launched
    And a new part document named "ParametricBlock"
    When I create a 2D sketch on the xy plane
    And I draw a closed 20.0 by 10.0 mm rectangle in the active sketch
    And I extrude the active sketch by "12 mm"
    Then the last feature detail reports kind "extrude"
    And the solid body has volume approximately 2.4 cm3 and 6 faces
    And the model reference keys report at least 1 persistent key
    When I edit the last feature distance to "20 mm"
    Then the solid body has volume approximately 4.0 cm3 and 6 faces
    When I undo the last transaction
    Then the solid body has volume approximately 2.4 cm3 and 6 faces
    When I redo the last transaction
    Then the solid body has volume approximately 4.0 cm3 and 6 faces
    And no synthetic input provenance was recorded
