Feature: yoshida6 is marked as not yet bound in the language READMEs

  Scenario: Language READMEs mark yoshida6 as not yet bound
    Given the seven language READMEs python, wasm/js, go, r, fortran, java and csharp
    When the pages check reads them
    Then each has the line "Not in this language: yoshida6 (not yet in the binding)"
