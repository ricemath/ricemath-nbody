Feature: yoshida6 is on the pages of the languages that bind it

  Scenario: Pages of bound languages have the function
    Given the language pages of python, java, csharp, r, fortran, perl, matlab, excel-xll, c, wasm/js, ada and excel
    When the pages check reads them
    Then each has a yoshida6 section with the plain words of docs/pages/functions.md
    And no page keeps the line "Not in this language: yoshida6 (not yet in the binding)"
