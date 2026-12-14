I will inspect the plan and Perl release files first, as required by repository instructions.
I will add the scoped CPAN workflow, install guidance, and a static workflow assertion.
I will run the Perl-focused checks and project gate without network access.
Added the workflow, repository assertion, and install guidance.
Checking the focused Perl tests and formatting now.
Focused tests exposed an assertion mismatch from the inline YAML tag list and absent built C library for docs examples. Fixed the assertion shape; will build locally and rerun.
Focused tests pass after correcting the workflow assertions; running full project gate next.
Gate passed prerequisite checks, formatting, Clippy, and lint; the remaining Perl and final gate sections are still running.
