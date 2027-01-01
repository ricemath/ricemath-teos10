I will inspect the COBOL binding, its replay tests, and the language coverage checker.
I will add the 32 requested CALL forms and only add replay tests where coverage is absent.
I will regenerate the COBOL gap list and run focused checks; the full gate is reserved for the factory.

Inspected existing dispatch: all 16 plain calls exist; seven uncertain forms have oracle replay, so the existing replay will also exercise the 16 public uncertain aliases with exact inputs.
