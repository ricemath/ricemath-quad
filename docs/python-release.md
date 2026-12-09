# Releasing the Python package pyrmathquad

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: no token and no secret.

## One-time setup

Create the trusted publisher on PyPI before the first release. Its fields:

- PyPI project: `pyrmathquad`
- owner: `ricemath`
- repository: `ricemath-quad`
- workflow: `wheels.yml`
- environment: `pypi`

## Version

The version of the Python package follows the version of the crate `ricemath-quad`: `version` in
`python/pyproject.toml` equals `version` in the root `Cargo.toml`, and the gate checks this.
The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
   The workflow fails before upload if the tag and the version differ.

The Rust tag `v*` does not start this workflow.
