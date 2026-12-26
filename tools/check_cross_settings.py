#!/usr/bin/env python3
"""Check that the emulated job of release-ci.yml gives every `cross test` step the cross settings.

Standard library only. The job `emulated` must set CROSS_CONFIG in its env to
`${{ github.workspace }}/.github/cross.toml`; the QEMU handler install (tonistiigi/binfmt) must
come before the first `cross test`; .github/cross.toml must have one table for each matrix target,
and the targets s390x and powerpc64le must use `runner = "native"`.

Usage: check_cross_settings.py [--self-test] [WORKFLOW [CROSS_TOML]]
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/release-ci.yml")
CROSS_TOML = Path(".github/cross.toml")
NATIVE_TARGETS = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")
CROSS_ENV = "CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"


def job_lines(text, job):
    """Return the lines of the top-level job `job` (its header line is the first line)."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if line == f"  {job}:":
            start = index
            break
    if start is None:
        raise SystemExit(f"release-ci.yml: job {job} is missing")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[index]):
            end = index
            break
    return lines[start:end]


def matrix_targets(lines):
    targets = []
    in_target = False
    for line in lines:
        if re.match(r"^        target:\s*$", line):
            in_target = True
            continue
        if in_target:
            match = re.match(r"^          - (\S+)\s*$", line)
            if match:
                targets.append(match.group(1))
            else:
                break
    return targets


def check_workflow(text):
    """Return a list of problems in the workflow text (empty when it is correct)."""
    problems = []
    lines = job_lines(text, "emulated")
    job_text = "\n".join(lines)
    env_match = re.search(r"^    env:\s*\n((?:      .*\n?)*)", job_text + "\n", re.MULTILINE)
    if env_match is None or CROSS_ENV not in env_match.group(1):
        problems.append("job emulated: env has no " + CROSS_ENV)
    binfmt = [i for i, line in enumerate(lines) if "tonistiigi/binfmt" in line]
    cross = [i for i, line in enumerate(lines) if "cross test" in line]
    if not cross:
        problems.append("job emulated: no cross test step")
    if not binfmt:
        problems.append("job emulated: no QEMU handler install (tonistiigi/binfmt)")
    elif cross and binfmt[0] > cross[0]:
        problems.append("job emulated: QEMU handler install comes after the first cross test")
    if not matrix_targets(lines):
        problems.append("job emulated: matrix target list is empty")
    return problems


def check_cross_toml(text, targets):
    """Return a list of problems in the cross settings (empty when it is correct)."""
    problems = []
    tables = {}
    current = None
    for line in text.splitlines():
        header = re.match(r"^\[target\.([^\]]+)\]\s*$", line.strip())
        if header:
            current = header.group(1)
            tables[current] = None
        elif current is not None:
            runner = re.match(r'^runner\s*=\s*"([^"]+)"\s*$', line.strip())
            if runner:
                tables[current] = runner.group(1)
    for target in targets:
        if target not in tables:
            problems.append(f"cross.toml: no table for target {target}")
        elif target in NATIVE_TARGETS and tables[target] != "native":
            problems.append(f'cross.toml: target {target} has no runner = "native"')
    return problems


def self_test(workflow_text, toml_text):
    """The check must fail on the old text (no CROSS_CONFIG) and pass on the current text."""
    old = workflow_text.replace("\n" + "  " * 2 + "emulated:", "\n  emulated:")
    old = "\n".join(line for line in old.splitlines() if CROSS_ENV not in line) + "\n"
    if not check_workflow(old):
        raise SystemExit("self-test: the check did not fail on the workflow without CROSS_CONFIG")
    if check_workflow(workflow_text):
        raise SystemExit("self-test: the current workflow fails the check")
    targets = matrix_targets(job_lines(workflow_text, "emulated"))
    no_native = toml_text.replace('runner = "native"', "")
    if not check_cross_toml(no_native, targets):
        raise SystemExit("self-test: the check did not fail on a cross.toml without native runners")
    print("self-test: check fails on the old text and passes on the current text")


def main(argv):
    args = [a for a in argv if a != "--self-test"]
    workflow = Path(args[0]) if args else WORKFLOW
    toml = Path(args[1]) if len(args) > 1 else CROSS_TOML
    workflow_text = workflow.read_text(encoding="utf-8")
    toml_text = toml.read_text(encoding="utf-8")
    if "--self-test" in argv:
        self_test(workflow_text, toml_text)
    problems = check_workflow(workflow_text)
    targets = matrix_targets(job_lines(workflow_text, "emulated"))
    problems += check_cross_toml(toml_text, targets)
    if problems:
        for problem in problems:
            print(f"cross settings: {problem}", file=sys.stderr)
        raise SystemExit(1)
    print(f"cross settings: {len(targets)} targets, every cross test step has the settings file")


if __name__ == "__main__":
    main(sys.argv[1:])
