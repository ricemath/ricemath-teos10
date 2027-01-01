"""The installed package carries the same assistant catalog as the documentation."""

from importlib.resources import files
from pathlib import Path


def test_assistant_resource() -> None:
    """Opening the package resource returns the exact documented catalog bytes."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert files("pyrmathteos10").joinpath("assistant.json").read_bytes() == source.read_bytes()


if __name__ == "__main__":
    test_assistant_resource()
    print("assistant: installed package resource matches documentation")
