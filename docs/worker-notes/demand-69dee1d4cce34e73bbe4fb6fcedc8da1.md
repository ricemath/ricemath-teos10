start: resolve CHANGELOG conflict, then check if BulkStatistics already exists in src
added call_batch_stats in src/bulk.rs; next: tests/bulk_stats.rs, spec, docs, then cargo test
tests pass (bulk_stats); docs/spec/changelog added; running check_specs, check_pages, bulk tests, clippy
clippy clean, tests pass; done except full gate (not run)
