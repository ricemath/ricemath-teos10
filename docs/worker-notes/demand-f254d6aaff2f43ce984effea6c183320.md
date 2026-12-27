I will reproduce the retained language-page test failures in the packaged crate.
I will inspect the page checks and packaging configuration, then make the smallest scoped correction.
I will preserve page examples and public commands, and run the relevant checks without the full gate.
The three language-page tests and check_pages pass in the checkout; the package excludes their page inputs but includes their standalone test target. I will reproduce that packaged failure and relocate the unchanged checks into the existing repository-only doc_links suite.
Moved all three unchanged page tests into tests/doc_links.rs, whose Cargo package exclusion already matches their repository-only inputs. All four doc_links tests and both check_pages modes pass. The package reproduction is still compiling; formatting and focused Clippy are being checked.
The pre-fix package test reproduced all three retained failures: missing page files caused NotFound panics. The fixed package test is running now; formatting and focused Clippy passed. The supplied base predates the standalone test file, so direct base comparison is unavailable for that file.
The supplied base also predates the retained page edits, so whole-page byte comparisons to it do not apply. The current run changes only test placement. The corrected package suite is compiling; repository lint checks are running.
