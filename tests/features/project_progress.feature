Feature: Project progress block in README
  Scenario: README refresh uses ordinary project tasks
    Given README.md with a factory-progress block between one pair of markers
    When the progress block is refreshed by an ordinary project task
    Then only the progress block in README.md changes
    And no direct development-branch push occurs
    And the test runs under one minute
