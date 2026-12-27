# Worker notes demand-f2584ea317d94fa88e779ee91c6fc5fc
- Plan: copy all capi/include/*.h in c-release.yml archive step, add header-list check, C99/C++11 compile test per header, add test reading workflow vs capi/include, update CHANGELOG.d and docs.
- Keep changes minimal; run only focused tests, not full gate.
- Plan detail: stage glob; per-header C99/C++11 compile; all-in link; listing diff; rust test in capi/tests/c_release_workflow.rs; docs/c-api.md list headers; CHANGELOG.md.
- workflow + rust test done; tests pass? checking; next docs/CHANGELOG
- docs/c-api.md, CHANGELOG.md done. Rerun c_release_workflow test then commit. Not run: whole gate (per budget); docs/sources/ci has no pinned copy.
