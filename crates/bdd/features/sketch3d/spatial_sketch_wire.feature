Feature: Spatial Sketch 3D Workflow Discovery
  Black-box verification that 3D sketch commands and part workflows are exposed
  through the unified command catalog and wire boundary.

  Scenario: Search 3D sketch and work-feature commands in a part document
    Given Oblikovati is launched
    And a new part document named "SpatialPart"
    When I search commands for "sketch"
    And I pump the desktop until the window title contains "SpatialPart"
    Then the open document list contains "SpatialPart"
    And the command search results include "Sketch.Line"
    And no synthetic input provenance was recorded
