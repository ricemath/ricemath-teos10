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
    project = next(
        element for _, element in parser.read_events() if element.tag == namespace + "project"
    )
    version = project.findtext(namespace + "version")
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
