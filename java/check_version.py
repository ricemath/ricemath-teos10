"""Check package versions and require an exact version match for tag refs."""

import os
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path


def main() -> int:
    """Validate the repository versions and the optional release tag."""
    root = Path(__file__).resolve().parent.parent
    parser = ET.XMLPullParser(events=("end",))
    parser.feed((root / "java/pom.xml").read_bytes())
    parser.close()
    namespace = "{http://maven.apache.org/POM/4.0.0}"
    version = next(
        event[-1].findtext(namespace + "version")
        for event in parser.read_events()
        if isinstance(event[-1], ET.Element) and event[-1].tag == namespace + "project"
    )
    if not version:
        sys.exit("missing POM version")
    for name in ("Cargo.toml", "capi/Cargo.toml"):
        with (root / name).open("rb") as manifest:
            cargo_version = tomllib.load(manifest)["package"]["version"]
        if version != cargo_version:
            sys.exit(f"POM/{name} version mismatch: {version!r} != {cargo_version!r}")
    if os.environ.get("GITHUB_REF_TYPE") == "tag":
        tag = os.environ.get("GITHUB_REF_NAME", "")
        expected = "v" + version
        if tag != expected:
            sys.exit(f"tag/POM version mismatch: {tag!r} != {expected!r}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
