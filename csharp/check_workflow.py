"""Check .github/workflows/nuget.yml: tag-only publish, pinned actions, no foreign workflow."""
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
errors = []

uses = [ln for ln in text.splitlines() if ln.strip().lstrip("- ").startswith("uses:")]
for line in uses:
    spec = line.split("uses:", 1)[1].strip()
    if not re.match(r"^[\w.-]+/[\w./-]+@[0-9a-f]{40}( #.*)?$", spec):
        errors.append("action not pinned to a full commit id: " + line.strip())
    if spec.startswith("ricemath/") or ".github/workflows/" in spec:
        errors.append("uses names a workflow of another repository: " + line.strip())

publish = text.split("\n  publish:", 1)
if len(publish) != 2:
    errors.append("no publish job")
else:
    job = publish[1]
    if "refs/tags/v" not in job or "github.ref_type == 'tag'" not in job:
        errors.append("publish job is not limited to a v* tag")
    if "environment: nuget" not in job:
        errors.append("publish job has no environment nuget")
    if "NUGET_API_KEY" not in job or "::error::" not in job:
        errors.append("publish job does not stop with a message when the secret is missing")
    if "--skip-duplicate" not in job and "already on NuGet" not in job:
        errors.append("publish job does not skip a version that is already on NuGet")
head = text.split("\njobs:", 1)[0]
if "tags: ['v*']" not in head or "workflow_dispatch" not in head:
    errors.append("triggers must be the v* tag and workflow_dispatch")
if text.count("environment:") != 1:
    errors.append("only the publish job may name an environment")

for e in errors:
    print("nuget.yml:", e, file=sys.stderr)
sys.exit(1 if errors else 0)
