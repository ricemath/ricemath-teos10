# Releasing the Python package pyrmathteos10

The package is published to PyPI by the workflow `.github/workflows/wheels.yml`, through PyPI
trusted publishing: there is no API token and no secret. Nothing is uploaded until a tag
`py-v<version>` is pushed.

## Version

The Python package version follows the version of the Rust crate `ricemath-teos10`: `version` in
`python/pyproject.toml` equals `version` in the root `Cargo.toml`, and `tools/gate.sh` fails when
they differ. The first PyPI release is `0.1.1`, and its tag is `py-v0.1.1`.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI for the project `pyrmathteos10` before the first release,
with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathteos10` |
| Owner | `ricemath` |
| Repository | `ricemath-teos10` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. Bump `version` in `python/pyproject.toml` and in the root `Cargo.toml` to the same value
   (for example `0.1.1`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch (for example `py-v0.1.1`).
4. The workflow builds the wheels for every platform, checks that the `version` in
   `python/pyproject.toml` equals the tag without `py-v`, checks that every file in `dist` starts
   with `pyrmathteos10-`, and publishes them with `pypa/gh-action-pypi-publish`.

A `v*` tag (the Rust crate) does not start the workflow. A run can also be started by hand with
`workflow_dispatch`; the publish job runs only for a `py-v*` tag, so a manual run builds the wheels
and does not upload them.
