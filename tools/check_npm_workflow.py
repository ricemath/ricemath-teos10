"""Check the npm publish workflow: tags, dry run, environment and pinned actions.

Usage:
  python3 -I tools/check_npm_workflow.py FILE
  python3 -I tools/check_npm_workflow.py --self-test

Rules: a step that runs `npm publish` without `--dry-run` must run only on a tag
`npm-v*` (its `if:` names github.ref_type == 'tag' and startsWith(github.ref_name,
'npm-v') and never names workflow_dispatch); its job must set `environment: npm`;
the `on:` tags must be `npm-v*` only; the tag/version check must compare
`npm-v$version` with wasm/js/package.json; every `uses:` must pin a 40-character
commit sha. Standard library only.
"""

import re
import sys
from pathlib import Path

PUBLISH_RE = re.compile(r"\bnpm publish\b")
JOB_RE = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
STEP_RE = re.compile(r"^      - ")
TOP_RE = re.compile(r"^\S|^  \S")
STEP_IF_RE = re.compile(r"^        if:\s*(.+)$", re.MULTILINE)
ENV_NPM_RE = re.compile(r"^    environment:\s*npm\s*$", re.MULTILINE)
TAG_INLINE_RE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
TAG_BLOCK_RE = re.compile(r"^\s*tags:\s*$")
TAG_ITEM_RE = re.compile(r"^\s+-\s*(.+?)\s*$")
USES_RE = re.compile(r"^\s*-?\s*uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}(\s|$)")
TAG_TEST = "github.ref_type == 'tag'"
PREFIX_TEST = "startsWith(github.ref_name, 'npm-v')"


def is_boundary(line: str) -> bool:
    """Return True for a line that starts a step or a top-level key."""
    return bool(STEP_RE.match(line) or TOP_RE.match(line))


def step_text(lines: list[str], index: int) -> str:
    """Return the text of the step that holds line index."""
    start = index
    while start > 0 and not is_boundary(lines[start]):
        start -= 1
    end = index + 1
    while end < len(lines) and not is_boundary(lines[end]):
        end += 1
    return "\n".join(lines[start:end])


def job_text(lines: list[str], index: int) -> str:
    """Return the text of the job that holds line index."""
    start = index
    while start > 0 and not JOB_RE.match(lines[start]):
        start -= 1
    end = index + 1
    while end < len(lines) and not JOB_RE.match(lines[end]):
        end += 1
    return "\n".join(lines[start:end])


def tag_patterns(lines: list[str]) -> list[tuple[int, list[str]]]:
    """Return (line number, tag patterns) for each tags: key."""
    found: list[tuple[int, list[str]]] = []
    for number, line in enumerate(lines, 1):
        inline = TAG_INLINE_RE.match(line)
        if inline:
            items = [p.strip().strip("'\"") for p in inline.group(1).split(",")]
            found.append((number, [item for item in items if item]))
        elif TAG_BLOCK_RE.match(line):
            items = []
            for follow in lines[number:]:
                item = TAG_ITEM_RE.match(follow)
                if not item:
                    break
                items.append(item.group(1).strip("'\""))
            found.append((number, items))
    return found


def check_tags(lines: list[str], name: str) -> list[str]:
    """Check that the tags trigger is npm-v* only."""
    found = tag_patterns(lines)
    if not found:
        return [f"{name}:1: no tags trigger: the publish must start on a tag npm-v*"]
    return [
        f"{name}:{number}: tag pattern must be npm-v* only, found {items}"
        for number, items in found
        if items != ["npm-v*"]
    ]


def check_publish(lines: list[str], name: str) -> list[str]:
    """Check each npm publish line that has no --dry-run."""
    problems: list[str] = []
    for number, line in enumerate(lines, 1):
        if not PUBLISH_RE.search(line) or "--dry-run" in line:
            continue
        index = number - 1
        found_if = STEP_IF_RE.search(step_text(lines, index))
        condition = found_if.group(1) if found_if else ""
        if TAG_TEST not in condition or PREFIX_TEST not in condition:
            problems.append(
                f"{name}:{number}: npm publish without --dry-run must run only on "
                "a tag npm-v* (its step if: lacks the tag test)"
            )
        if "workflow_dispatch" in condition:
            problems.append(
                f"{name}:{number}: npm publish without --dry-run "
                "can run on workflow_dispatch"
            )
        if not ENV_NPM_RE.search(job_text(lines, index)):
            problems.append(
                f"{name}:{number}: the job of npm publish has no environment: npm"
            )
    return problems


def check_version(lines: list[str], name: str) -> list[str]:
    """Check that the tag/version check exists and reads wasm/js/package.json."""
    if not any("npm-v$version" in line and "!=" in line for line in lines):
        return [
            f"{name}:1: tag/version check missing: compare the tag with npm-v$version"
        ]
    if not any("wasm/js/package.json" in line for line in lines):
        return [f"{name}:1: tag/version check must read wasm/js/package.json"]
    return []


def check_pins(lines: list[str], name: str) -> list[str]:
    """Check that every uses: line pins an action by a 40-character sha."""
    problems: list[str] = []
    for number, line in enumerate(lines, 1):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(1)):
            problems.append(
                f"{name}:{number}: action is not pinned by a 40-character sha"
            )
    return problems


def check(text: str, name: str = "npm.yml") -> list[str]:
    """Return the problems of a workflow text; an empty list means it passes."""
    lines = text.splitlines()
    return (
        check_tags(lines, name)
        + check_publish(lines, name)
        + check_version(lines, name)
        + check_pins(lines, name)
    )


TEMPLATE = """\
name: npm
on:
  push:
    tags: [@TAG@]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@@PIN@ # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          @VERSION_LINE@
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: @PUBLISH_IF@
    runs-on: ubuntu-24.04
@ENV@
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        if: @PUBLISH_IF@
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

DISPATCH_OR_TAG = "github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'"
GOOD_PARTS = {
    "TAG": "'npm-v*'",
    "PIN": "11bd71901bbe5b1630ceea73d27597364c9af683",
    "VERSION_LINE": 'if [ "$TAG" != "npm-v$version" ]; then exit 1; fi',
    "PUBLISH_IF": "github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
    "ENV": "    environment: npm",
}


def render(**changes: str) -> str:
    """Return the template with the GOOD parts, changed where a case asks for it."""
    parts = {**GOOD_PARTS, **changes}
    text = TEMPLATE
    for key, value in parts.items():
        text = text.replace(f"@{key}@", value)
    return text


def self_test() -> int:
    """Run the good file and each failure case; return 0 when all pass."""
    failures: list[str] = []
    good_problems = check(render())
    if good_problems:
        failures.append(f"good file reported: {good_problems}")
    cases = {
        "publish without dry-run on workflow_dispatch": (
            render(PUBLISH_IF=DISPATCH_OR_TAG),
            "can run on workflow_dispatch",
        ),
        "publish job without environment npm": (
            render(ENV=""),
            "has no environment: npm",
        ),
        "tag pattern not npm-v*": (
            render(TAG="'v*'"),
            "tag pattern must be npm-v* only",
        ),
        "tag/version check missing": (
            render(VERSION_LINE="true"),
            "tag/version check missing",
        ),
        "action not pinned by sha": (
            render(PIN="v4"),
            "not pinned by a 40-character sha",
        ),
    }
    for label, (text, expected) in cases.items():
        found = check(text)
        if not any(expected in item for item in found):
            failures.append(f"{label}: expected '{expected}', got {found}")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"self-test: {len(cases) + 1} cases passed")
    return 0


def main(argv: list[str]) -> int:
    """Check one workflow file, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    problems = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for item in problems:
        print(item, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
