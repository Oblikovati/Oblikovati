Feature: Assembly Component Placement
  Black-box verification of placing an authored part into an assembly document
  and asserting the live occurrence list over oblikovati-api.

  Scenario: Author a part and place it as an occurrence in an assembly
    Given Oblikovati is launched
    And a new part document named "LeafBracket"
    When I create a 2D sketch on the xy plane
    And I draw a closed 20.0 by 10.0 mm rectangle in the active sketch
    And I extrude the active sketch by "14 mm"
    And I create a new assembly document named "TopAssembly"
    And I place the last part into the active assembly as "LeafBracket:1"
    Then the active assembly lists 1 occurrence named "LeafBracket:1"
    And no synthetic input provenance was recorded
