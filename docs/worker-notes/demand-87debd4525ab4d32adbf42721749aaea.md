Start: bibliography check says src/bulk.rs differs from --write output; and rustdoc test wants References link in call_batch_stats. Plan: run tools/bibliography.py --write, run tests/bulk.rs test.
Moved crate::rho link to Usage text (bibliography --write strips it from References); running check and tests.
Check ok, bulk and bulk_stats tests pass, doc clean. Committing.
