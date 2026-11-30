Feature: Extrude a closed two-arc, two-line profile on a tilted work plane

  Scenario: Cut in both directions, Join, and New Solid with a closed two-arc, two-line profile
    Given a new part document with a 43.1 mm radius cylinder for two-arc two-line extrusion
    When the user authors the closed two-arc, two-line profile on the tilted work plane
    Then the two-arc two-line sketch reports one closed profile
    When the user extrudes the two-arc two-line profile as Cut positive, Cut negative, Join, and New Solid
    Then all four two-arc two-line extrusion operations succeed
