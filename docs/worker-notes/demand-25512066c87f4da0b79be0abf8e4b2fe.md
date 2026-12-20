The root Cargo.toml is already version 0.1.2 but retains its publication guard.
Remove only the guard comment and publish = false from that manifest.
Leave other manifests, release history, and the task plan unchanged.
Run the repository gate and verify the exact manifest diff; this note is required by the run instructions.
Verified the exact two-line manifest removal and unchanged version; prerequisite, package, fixture, spec, and release-version checks passed; the full gate continues.
