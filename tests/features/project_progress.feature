Feature: README factory-progress block

  Scenario: README refresh uses ordinary project tasks
    Given README.md with one factory-progress marker pair
    When the supplied progress block is written
    Then README.md holds exactly that block between one pair of markers
    And only the progress block in README.md changes
    And no direct development-branch push occurs
