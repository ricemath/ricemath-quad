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

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0` for version `0.1.0`.
   The workflow fails before upload if the tag and the version differ.

The Rust tag `v*` does not start this workflow.
