Review the existing XLL documentation and harness carried into this checkout.
Keep changes within the named task paths and the required worker notes.
Check documentation/example failures, fix the remaining lint issue, and run tools/gate.sh.
No Git writes, publishing, service changes, or fixture edits.
Confirmed lint failure: harness.c has two documented include exceptions, baseline had one. Applied the owner-approved count change only.
Lint passes after the one-line baseline fix. Existing guide covers all 73 UDFs, unsigned installation, ABI declarations, and computed examples; full gate is running.
README compared with the dependency merge: exactly the requested XLL bullet. Gate passed formatting, Clippy, and lint baseline checks; waiting for remaining checks.
