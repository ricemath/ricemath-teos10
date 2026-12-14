Continue the existing C release workflow and preserve its acceptance criteria.
Read the repository rules and release files before making changes.
Resolve the retained retired macOS runner finding with supported runner labels.
Run the focused workflow tests and tools/gate.sh, then record the results.
The existing workflow uses retired macos-14 runners; the wheel workflow already uses macos-15-intel and macos-15. Added a focused regression test before changing the runner assignments.
