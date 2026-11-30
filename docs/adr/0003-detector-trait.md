# ADR 0003 · Keep drift comparison pure behind detector interfaces

**Status** Accepted

## Context

Version managers, executable discovery, environment variables, and service status vary across machines. Tests and renderers need a stable representation of observations.

## Decision

Use the `Detector` trait to identify a runtime probe and return a typed version observation. Run filesystem reads, process execution, environment lookups, and Docker queries in the detection layer. Keep `Differ::diff` pure. It takes an `EnvSpec` and a `DetectedEnvironment` and returns structured findings without I/O.

Node resolution records the first usable declaration or manager selection as context. The drift comparison uses the version from the active executable.

## Consequences

Tests can construct observations and exercise comparisons deterministically. Probes can evolve while keeping the comparison interface stable. Both probes and the pure comparison currently live in `envsync-core`, with the I/O boundary between modules.
