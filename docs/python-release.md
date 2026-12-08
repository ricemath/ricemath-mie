# Releasing pyrmathmie to PyPI

The wheels are built and published by `.github/workflows/wheels.yml`. The publish job runs only
when a tag `py-v*` is pushed, and it uses PyPI trusted publishing: there is no API token and no
secret in the repository.

## One-time setup: the trusted publisher

Create a trusted publisher on PyPI before the first release. It needs these fields:

- PyPI project: `pyrmathmie`
- Owner: `ricemath`
- Repository: `ricemath-mie`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` to the new version, for example `0.1.1`.
2. Merge the change to the `main` branch.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The workflow builds the wheels for every platform, checks that the version of
   `python/pyproject.toml` equals the tag, checks that every file in `dist` starts with
   `pyrmathmie-`, and then uploads the wheels to PyPI.

A tag `v*` (the Rust crate tag, for example `v0.1.0`) does not start this workflow.
