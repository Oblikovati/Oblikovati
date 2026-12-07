Feature: Planar Sketch Authoring
  Black-box verification of 2D sketch creation, closed profile authoring, and solver DOF status.

  Scenario: Author a closed rectangular sketch and inspect entities and DOF
    Given Oblikovati is launched
    And a new part document named "SketchPlate"
    When I create a 2D sketch on the xy plane
    And I draw a closed 20.0 by 10.0 mm rectangle in the active sketch
    Then the active sketch has at least 4 entities
    And the active sketch constraint status reports a non-negative DOF
    And no synthetic input provenance was recorded
