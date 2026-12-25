Feature: yoshida6 is on the pages of the languages that bind it

  Scenario: Pages of bound languages have the function, the others name it as missing
    Given the language pages of python, java, csharp, r, fortran, perl, matlab, excel-xll and c
    When the pages check reads them
    Then each has a yoshida6 section with the plain words of docs/pages/functions.md
    And the pages of wasm/js, ada and excel keep the line "Not in this language: yoshida6 (not yet in the binding)"
