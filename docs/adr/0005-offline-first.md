# ADR 0005 · Keep environment checks local-first

**Status** Accepted

## Context

Developers need to check their environment without signing in or sending machine inventory and variable values to a hosted service.

## Decision

Keep the specification, observations, reports, and fix previews local. EnvSync has no telemetry or cloud backend. Environment variable findings record presence or absence. The GitHub Action runs the same check inside its container and emits SARIF for the caller to handle.

## Consequences

Checks and previews need no EnvSync network service. They still depend on the tools and services available in the running environment. A confirmed fix may download a container image through Docker. The offline meaning of a `latest` version requirement is any valid installed version, since EnvSync does not query a registry for the newest release.
