# EnvSync problem statement

The same commit can pass on one developer’s machine and fail on another or in CI. Runtime versions, environment variables, local services, and configuration can drift independently. Developers often discover the mismatch through an application or test failure, then spend time reconstructing the environment before they can diagnose the code.

## Ranked developer pain points

This initial ranking is a hypothesis for a team with multiple local services and CI. Impact takes precedence, with frequency breaking ties.

| Rank | Pain point | Expected frequency | Expected impact | What developers see |
|---|---|---|---|---|
| 1 | Local and CI environments diverge | High | High | Tests pass locally but fail on the runner because its toolchain, variables, or service defaults differ. The pull request stalls while developers reproduce the failure. |
| 2 | Runtime or tool versions drift | High | High | `PATH` resolves to a different Node, Python, or package manager version after an upgrade or branch switch. Installs and builds fail or produce different results. |
| 3 | Required environment variables are missing or stale | High | Medium | A new variable is absent locally, or an old endpoint remains exported. The failure surfaces at startup or when the affected feature runs. |
| 4 | Local services are stopped or unhealthy | Medium | Medium | A stopped database or a cache that has yet to become ready causes connection errors that resemble application bugs. |
| 5 | Local configuration diverges | Medium | Medium | An untracked override or outdated config file changes a port or feature flag, so teammates running the same commit see different behavior. |

## Quantifying “works on my machine”

- **Hours lost per week.** Use **1 hour per developer per week** as an initial planning assumption, based on two 30-minute drift incidents. Measure active troubleshooting time across a four-week pilot and divide by participating developer-weeks, including weeks with zero incidents.
- **Share of bugs.** A study of software build systems classified **12.86% of sampled build-system bugs** as configuration bugs. This is a reference point for a related problem. For the pilot, divide confirmed environment-drift incidents by all triaged bug reports in the same period, counting an incident only if restoring the declared environment resolves the failure with the application code unchanged. [An Empirical Study of Bugs in Software Build Systems](https://research.monash.edu/en/publications/an-empirical-study-of-bugs-in-software-build-systems/)
