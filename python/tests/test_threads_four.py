# Copyright (c) 2026 Kevin J. Rice
"""Run the replay rows on four threads and keep the GIL state across the import."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from typing import TYPE_CHECKING

from .test_replay import expect, read_rows, row_call
from .test_threads import outcome

if TYPE_CHECKING:
    from .test_threads import Call

THREADS = 4
GIL_SCRIPT = (
    "import sys\n"
    "before = getattr(sys, '_is_gil_enabled', None)\n"
    "before = None if before is None else before()\n"
    "import pyrmathteos10\n"
    "after = getattr(sys, '_is_gil_enabled', None)\n"
    "after = None if after is None else after()\n"
    "print(before, after)\n"
)


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = read_rows()
    calls: list[Call] = [row_call(row) for row in rows]
    serial = [outcome(call) for call in calls]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        for index, actual in enumerate(executor.map(outcome, calls)):
            expect(ok=actual == serial[index], message=f"four-thread call {index} differs")


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    done = subprocess.run(  # noqa: S603 - the interpreter is this one; the script is a constant.
        [sys.executable, "-c", GIL_SCRIPT], capture_output=True, text=True, check=True
    )
    before, after = done.stdout.split()
    # A build without `sys._is_gil_enabled` prints None twice; a build with the GIL on prints True.
    expect(ok=not (before == "False" and after != "False"), message=f"GIL turned on: {done.stdout}")
