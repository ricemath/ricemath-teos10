# Worker notes: deconflict dev-001 into TEOS10-X63-AIR-SATURATED-FREEZING-CORRE-MLXL

- Only one conflicted file: docs/expansion/x63-air-saturated-freezing-corre.md.
- The conflict is two additive "Worker line" paragraphs (MLXL from HEAD, ADAPL from dev-001) at the same spot.
- Resolution: keep both paragraphs, separated by a blank line, drop the markers. Neither side's intent is lost.
- Checked: no conflict markers remain (grep finds none).
- Left the commit to the launcher, as the run brief says (no git merge or commit from the worker).
