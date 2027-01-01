# SVERIF follow-ups (recheck 5)

Open, with the reason. Grade: B.

| Item | Reason | Needed |
|---|---|---|
| Route X (D1.9, D2.2 and route X parts of D2.3 to D2.13) | `import gsw` fails; no independent upstream value source may be used. Limit. | Run `tools/sverif/fresh_points.py` where an unmodified gsw is installed, then replay the X column. |
| F3 binding evidence on the current head | Factory binding runs not done in this session. | Factory binding gate run. |
| D6.7 stale plan phrases | PLAN.md is protected. Limit. | Owner authorizes a separate PLAN.md change. |
| D7.8 | Whole gate not run here. | Factory runs `tools/gate.sh`; expect exit 0 and GATE GREEN. |
| Universal claims (D3.1, D4.1, D4.17, D6.6 prose, D7.3) | Tests cover stated inputs only. | Function-specific scales and repeat-call coverage. |
