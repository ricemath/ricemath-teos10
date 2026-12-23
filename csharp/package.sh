#!/usr/bin/env bash
# Build the NuGet package RiceMath.Teos10 and replay the C# tests against it.
#   csharp/package.sh stage <rid> <library-file>   copy a C library into target/nuget-stage/runtimes/<rid>/native/
#   csharp/package.sh pack                         dotnet pack into target/nuget and check the metadata
#   csharp/package.sh replay                       run the replay against the package only (no other source)
#   csharp/package.sh host-rid                     print the runtime id of this machine
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
stage="$root/target/nuget-stage"
out="$root/target/nuget"
cache="$root/target/nuget-cache"

version() { sed -n 's/^version = "\([^"]*\)"/\1/p' "$root/Cargo.toml" | head -n 1; }

case "${1:-}" in
host-rid)
  case "$(uname -s)" in Linux) os=linux ;; Darwin) os=osx ;; *) os=win ;; esac
  case "$(uname -m)" in aarch64 | arm64) arch=arm64 ;; *) arch=x64 ;; esac
  echo "$os-$arch"
  ;;
stage)
  mkdir -p "$stage/runtimes/$2/native"
  cp "$3" "$stage/runtimes/$2/native/"
  ;;
pack)
  v="$(version)"
  test -n "$v"
  dotnet pack "$root/csharp/src/RiceMath.Teos10.csproj" -c Release --nologo -v q \
    -p:NativeStage="$stage" -o "$out"
  python3 -I - "$out/RiceMath.Teos10.$v.nupkg" "$v" <<'PY'
import re, sys, zipfile
path, want = sys.argv[1], sys.argv[2]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode()
def field(tag):
    m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (tag, tag), nuspec)
    return m.group(1) if m else ""
assert field("id") == "RiceMath.Teos10", field("id")
assert field("version") == want, "package version %s is not Cargo.toml version %s" % (field("version"), want)
assert field("license") == "MIT OR Apache-2.0", field("license")
assert field("readme") == "README.md", "readme"
assert "README.md" in names, "README.md missing"
assert 'url="https://github.com/ricemath/ricemath-teos10"' in nuspec, "repository url"
assert field("projectUrl").rstrip("/") == "https://ricemath.com", "project url: " + field("projectUrl")
assert "<dependency " not in nuspec, "package has a dependency"
assert any(n.startswith("runtimes/") and "/native/" in n for n in names), "no native library"
assert any(n.endswith("RiceMath.Teos10.xml") for n in names), "no XML documentation"
print("package ok:", path)
PY
  ;;
replay)
  v="$(version)"
  env -u RICEMATH_TEOS10_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
    dotnet run -c Release --nologo -v q \
    --project "$root/csharp/tests/package/RiceMath.Teos10.PackageTests.csproj" \
    -p:TeosPackageVersion="$v" -p:RestoreSources="$out" -p:RestorePackagesPath="$cache"
  ;;
*)
  echo "usage: package.sh stage <rid> <file> | pack | replay | host-rid" >&2
  exit 2
  ;;
esac
