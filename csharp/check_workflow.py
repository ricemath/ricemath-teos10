"""Check .github/workflows/nuget.yml: no publish job, no secret, read-only, pinned actions, package replay."""
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
errors = []

for line in [ln for ln in text.splitlines() if ln.strip().lstrip("- ").startswith("uses:")]:
    spec = line.split("uses:", 1)[1].strip()
    if not re.match(r"^[\w.-]+/[\w./-]+@[0-9a-f]{40}( #.*)?$", spec):
        errors.append("action not pinned to a full commit id: " + line.strip())
    if spec.startswith("ricemath/") or ".github/workflows/" in spec:
        errors.append("uses names a workflow of another repository: " + line.strip())

if re.search(r"^\s+publish:", text, re.MULTILINE) or "nuget push" in text:
    errors.append("the workflow has a publish job")
if "secrets." in text or "NUGET_API_KEY" in text or "environment:" in text or "id-token" in text:
    errors.append("the workflow names a secret, an environment or a token permission")
if re.search(r"^\s+[\w-]+: write$", text, re.MULTILINE):
    errors.append("a permission above read")
if "permissions:\n  contents: read\n" not in text:
    errors.append("permissions must be contents: read")
head = text.split("\njobs:", 1)[0]
if "tags: ['v*']" not in head or "workflow_dispatch" not in head:
    errors.append("triggers must include the v* tag and workflow_dispatch")
if "name: nuget-package" not in text:
    errors.append("the artifact nuget-package is not uploaded")
if "bash csharp/pack.sh" not in text:
    errors.append("the package is not replayed with csharp/pack.sh")
if "ubuntu-24.04, ubuntu-24.04-arm, macos-15-intel, macos-15, windows-2025" not in text:
    errors.append("the package is not replayed on each platform")

for e in errors:
    print("nuget.yml:", e, file=sys.stderr)
sys.exit(1 if errors else 0)
