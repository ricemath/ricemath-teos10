# Copyright (c) 2026 Kevin J. Rice
"""Report the GIL state before and after the import of the package, in a fresh process."""

from __future__ import annotations

import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from multiprocessing.queues import Queue


def state() -> bool | None:
    """Return True or False when the build can tell, else None."""
    check = getattr(sys, "_is_gil_enabled", None)
    return None if check is None else bool(check())


def probe(queue: Queue[tuple[bool | None, bool | None]]) -> None:
    """Put the state before and after the import on the queue."""
    before = state()
    __import__("pyrmathteos10")
    queue.put((before, state()))
