I will reproduce the retained language-page test failures in the packaged crate.
I will inspect the page checks and packaging configuration, then make the smallest scoped correction.
I will preserve page examples and public commands, and run the relevant checks without the full gate.
The three language-page tests and check_pages pass in the checkout; the package excludes their page inputs but includes their standalone test target. I will reproduce that packaged failure and relocate the unchanged checks into the existing repository-only doc_links suite.
