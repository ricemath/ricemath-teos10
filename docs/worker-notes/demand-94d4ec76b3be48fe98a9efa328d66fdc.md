I will compare the current platform workflows with the supplied pinned templates.
I will preserve the wheel replay and publish behavior and check portable tests.
I will keep changes within the task paths and run the project gate.
The workflow evidence matches the pinned copies. Added the fetched CI document with the teos10 values; checking portable test helpers next.
Added explicit SKIP paths when python3 cannot start in three integration test files. Focused tests are compiling; next verify both available and missing Python paths.
All seven focused Rust tests passed. Running their compiled binaries with PATH=/nonexistent also passed and printed SKIP reasons. The full gate has started.
