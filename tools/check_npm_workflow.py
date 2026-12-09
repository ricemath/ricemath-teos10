#!/usr/bin/env python3
"""Check the npm publish workflow: tags, dry run, environment and pinned actions.

Usage:
  python3 -I tools/check_npm_workflow.py FILE
  python3 -I tools/check_npm_workflow.py --self-test

Rules: a step that runs `npm publish` without `--dry-run` must run only on a tag
`npm-v*` (its `if:` names github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v'),
and it never names workflow_dispatch); its job must set `environment: npm`; the `on:` tags
must be `npm-v*` only; the tag/version check must compare `npm-v$version` with
wasm/js/package.json; every `uses:` must pin a 40-character commit sha.
Standard library only.
"""

import re
import sys

PUBLISH_RE = re.compile(r"\bnpm publish\b")
JOB_RE = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
STEP_RE = re.compile(r"^      - ")
USES_RE = re.compile(r"^\s*-?\s*uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}(\s|$)")


def step_bounds(lines, index):
    """Return (start, end) of the step that holds line index (end is exclusive)."""
    start = index
    while start > 0 and not STEP_RE.match(lines[start]):
        if re.match(r"^\S|^  \S", lines[start]):
            break
        start -= 1
    end = index + 1
    while end < len(lines) and not STEP_RE.match(lines[end]) and not re.match(r"^\S|^  \S", lines[end]):
        end += 1
    return start, end


def job_bounds(lines, index):
    """Return the text of the job that holds line index."""
    start = index
    while start > 0 and not JOB_RE.match(lines[start]):
        start -= 1
    end = index + 1
    while end < len(lines) and not JOB_RE.match(lines[end]) and not re.match(r"^\S", lines[end]):
        end += 1
    return "\n".join(lines[start:end])


def check(text, name="npm.yml"):
    """Return a list of 'file:line: message' problems (empty when the workflow passes)."""
    problems = []
    lines = text.splitlines()

    def problem(number, message):
        problems.append(f"{name}:{number}: {message}")

    # Tag triggers: every tag pattern must be npm-v*, and at least one must exist.
    tag_patterns = []
    for number, line in enumerate(lines, 1):
        match = re.match(r"^\s*tags:\s*\[(.*)\]\s*$", line)
        if match:
            tag_patterns.append((number, [p.strip().strip("'\"") for p in match.group(1).split(",") if p.strip()]))
        elif re.match(r"^\s*tags:\s*$", line):
            entries = []
            for follow in lines[number:]:
                item = re.match(r"^\s+-\s*(.+?)\s*$", follow)
                if not item:
                    break
                entries.append(item.group(1).strip("'\""))
            tag_patterns.append((number, entries))
    if not tag_patterns:
        problems.append(f"{name}:1: no tags trigger: the publish must start on a tag npm-v*")
    for number, patterns in tag_patterns:
        if not patterns or any(p != "npm-v*" for p in patterns):
            problem(number, f"tag pattern must be npm-v* only, found {patterns}")

    # Dry run or publish: each npm publish line is checked.
    for number, line in enumerate(lines, 1):
        index = number - 1
        if not PUBLISH_RE.search(line) or "--dry-run" in line:
            continue
        start, end = step_bounds(lines, index)
        step_text = "\n".join(lines[start:end])
        if_match = re.search(r"^\s*if:\s*(.+)$", step_text, re.MULTIPLE if False else re.MULTILINE)
        condition = if_match.group(1) if if_match else ""
        if "github.ref_type == 'tag'" not in condition or "startsWith(github.ref_name, 'npm-v')" not in condition:
            problem(number, "npm publish without --dry-run must run only on a tag npm-v* (step if: lacks the tag test)")
        if "workflow_dispatch" in condition:
            problem(number, "npm publish without --dry-run can run on workflow_dispatch")
        if not re.search(r"^    environment:\s*npm\s*$", job_bounds(lines, index), re.MULTILINE):
            problem(number, "the job of npm publish has no environment: npm")

    # Tag/version check: the tag must equal npm-v plus the version in wasm/js/package.json.
    if not any("npm-v$version" in line and "!=" in line for line in lines):
        problems.append(f"{name}:1: tag/version check missing: compare the tag with npm-v$version")
    elif not any("wasm/js/package.json" in line for line in lines):
        problems.append(f"{name}:1: tag/version check must read wasm/js/package.json")

    # Every action is pinned by a full commit sha.
    for number, line in enumerate(lines, 1):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(1)):
            problem(number, f"action is not pinned by a 40-character sha: {match.group(1)}")

    return problems


GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test():
    failures = []
    if check(GOOD):
        failures.append(f"good file reported: {check(GOOD)}")

    cases = {
        "publish without dry-run on workflow_dispatch": (
            GOOD.replace(
                "        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n        working-directory: wasm/js\n        run: npm publish --provenance",
                "        if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'\n        working-directory: wasm/js\n        run: npm publish --provenance",
            ),
            "can run on workflow_dispatch",
        ),
        "publish job without environment npm": (
            GOOD.replace("    environment: npm\n", ""),
            "has no environment: npm",
        ),
        "tag pattern not npm-v*": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern must be npm-v*",
        ),
        "tag/version check missing": (
            GOOD.replace('if [ "$TAG" != "npm-v$version" ]; then exit 1; fi', "true"),
            "tag/version check missing",
        ),
        "action not pinned by sha": (
            GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "actions/checkout@v4"),
            "not pinned by a 40-character sha",
        ),
    }
    for label, (text, expected) in cases.items():
        found = check(text)
        if not any(expected in problem_text for problem_text in found):
            failures.append(f"{label}: expected '{expected}', got {found}")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"self-test: {len(cases) + 1} cases passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    with open(argv[0], encoding="utf-8") as handle:
        problems = check(handle.read(), argv[0])
    for problem_text in problems:
        print(problem_text, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
