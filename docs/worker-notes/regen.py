"""Run gen_readme.py then splice the generated tests into tests/doc_examples.rs."""
import subprocess, sys
r = subprocess.run([sys.executable, "docs/worker-notes/gen_readme.py"] + sys.argv[1:])
if r.returncode:
    raise SystemExit(1)
p = "tests/doc_examples.rs"
s = open(p).read()
s = s[:s.index("// ---- README examples")] + open("docs/worker-notes/generated_tests.rs").read()
open(p, "w").write(s)
