Start: fix lint/bloat findings in tools/sverif/fresh_points.py (576 lines, budget 400), then gate.
Rewrote generator compactly (adapters merged, dead ROOT/TEMP removed); gsw absent so TSV cannot be regenerated here.
Generator now 398 lines, ruff clean. Cannot run it: no gsw/mpmath here, so fresh_points.tsv stays stale and sverif tests still fail until regenerated on the oracle machine.
