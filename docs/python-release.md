# Releasing the Python package pyrmathnbody

The workflow `.github/workflows/wheels.yml` builds the wheels and, on a `py-v*` tag, publishes them
to PyPI with trusted publishing. No token or secret is used.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. The fields:

- PyPI project: `pyrmathnbody`
- Owner: `ricemath`
- Repository: `ricemath-nbody`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `0.1.1`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).

The tag starts `wheels.yml`. The build jobs make the wheels and run the replay tests. The `publish`
job then checks that the `version` in `python/pyproject.toml` equals the tag without `py-v`, checks
that every file in `dist` starts with `pyrmathnbody-`, and uploads the wheels with
`pypa/gh-action-pypi-publish`. A mismatch stops the job before anything is uploaded.

A push of a `v*` tag (the Rust release) does not start this workflow.
