Feature: Bulk documents
  Scenario: the guide has a section for each language
    Given docs/guide/bulk-data.md
    When a test reads it
    Then it has a section for each of R, MATLAB, Go, JavaScript (wasm), Java, C# and Fortran
    # tests/bulk_docs.rs: given_the_guide_when_it_is_read_then_it_has_a_section_for_each_language_of_the_row
  Scenario: README and CHANGELOG name the bulk call
    Given README.md and CHANGELOG.md
    When a test reads them
    Then both name the bulk call for the new languages
    # tests/bulk_docs.rs: given_readme_and_changelog_when_they_are_read_then_both_name_the_bulk_call_of_the_new_languages
