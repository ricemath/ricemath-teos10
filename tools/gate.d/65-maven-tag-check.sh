set -euo pipefail

python3 -I - <<'PY'
"""Exercise the Maven version program without runners, Maven or downloads."""
import os
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path.cwd()
version = ET.parse(root / 'java/pom.xml').findtext(
    '{http://maven.apache.org/POM/4.0.0}version')
assert version, 'missing POM version'
expected = 'v' + version
program = root / 'java/check_version.py'
for event, ref_type, ref_name, passes in [
    ('push', 'branch', 'not-a-tag', True),
    ('workflow_dispatch', 'branch', 'not-a-tag', True),
    ('push', 'tag', expected, True),
    ('workflow_dispatch', 'tag', expected, True),
    ('push', 'tag', 'v9.9.9', False),
    ('workflow_dispatch', 'tag', 'v9.9.9', False),
    ('push', 'tag', version, False),
    ('push', 'tag', expected + '-extra', False),
    ('push', 'tag', '', False),
    ('push', '', 'not-a-tag', True),
]:
    result = subprocess.run(
        [sys.executable, '-I', str(program)],
        env={**os.environ, 'GITHUB_EVENT_NAME': event,
             'GITHUB_REF_TYPE': ref_type, 'GITHUB_REF_NAME': ref_name},
        capture_output=True, text=True, check=False, timeout=10)
    assert result.returncode == (0 if passes else 1), (event, ref_type, ref_name, result)
    if not passes:
        assert 'tag/POM version mismatch' in result.stderr, result
        assert repr(ref_name) in result.stderr and repr(expected) in result.stderr, result

# Each manifest is checked even for branch builds; isolate changes from the checkout.
with tempfile.TemporaryDirectory() as directory:
    tree = Path(directory)
    (tree / 'java').mkdir()
    (tree / 'capi').mkdir()
    shutil.copyfile(program, tree / 'java/check_version.py')
    shutil.copyfile(root / 'java/pom.xml', tree / 'java/pom.xml')
    for changed in ('Cargo.toml', 'capi/Cargo.toml'):
        for name in ('Cargo.toml', 'capi/Cargo.toml'):
            contents = (root / name).read_text(encoding='utf-8')
            if name == changed:
                original = 'version = "' + version + '"'
                assert original in contents, name
                contents = contents.replace(original, 'version = "9.9.9"', 1)
            (tree / name).write_text(contents, encoding='utf-8')
        result = subprocess.run(
            [sys.executable, '-I', str(tree / 'java/check_version.py')],
            env={**os.environ, 'GITHUB_EVENT_NAME': 'push',
                 'GITHUB_REF_TYPE': 'branch', 'GITHUB_REF_NAME': 'not-a-tag'},
            capture_output=True, text=True, check=False, timeout=10)
        assert result.returncode == 1 and f'POM/{changed} version mismatch' in result.stderr, result
        assert repr(version) in result.stderr and repr('9.9.9') in result.stderr, result

workflow = (root / '.github/workflows/maven.yml').read_text(encoding='utf-8')
_, package = workflow.split('      - name: Check version and package all native libraries\n', 1)
step, _ = package.split('      - uses:', 1)
assert 'GITHUB_EVENT_NAME' not in step, 'package checks must use the ref type'
assert 'python3 -I java/check_version.py' in step, 'package must run the tested program'
assert "assert len(list(Path('java/src/main/resources/native').glob('*/*'))) == 5" in step
assert 'mvn -B -f java/pom.xml -DskipTests package' in step
print('Maven tag check: branch pushes pass; tags match strictly; package step checked')
PY
