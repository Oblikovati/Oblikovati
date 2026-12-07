Feature: Application Desktop Lifecycle
  Black-box verification of spawning the real oblikovati binary, creating documents,
  searching the unified command catalog, pumping desktop frames, and capturing a PNG.

  Scenario: Create a part document, search commands, pump frames, and capture viewport
    Given Oblikovati is launched
    When I create a new part document named "BlackBoxBracket"
    And I search commands for "extrude"
    And I pump the desktop until the window title contains "BlackBoxBracket"
    And I capture the viewport screenshot to "application-bracket.png"
    Then the open document list contains "BlackBoxBracket"
    And the command search results include "Create.Extrude"
    And the captured screenshot is a valid non-empty PNG
    And no synthetic input provenance was recorded
