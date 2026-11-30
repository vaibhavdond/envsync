# ADR 0004 · Preview fixes and confirm execution

**Status** Accepted

## Context

Changing local tools or services can disrupt work. Developers need to inspect the proposed commands and decide whether to proceed.

## Decision

Use a read-only preview as the default review and CI workflow. `envsync apply --dry-run` prints the shell and PowerShell plans. Plain `envsync apply` also shows the shell plan and defaults its confirmation prompt to **No**. Execution requires an explicit affirmative response, followed by another drift check.

Generate commands from supported operations and quote their arguments for the target shell. Automated service fixes can start a matching stopped container or create certain supported services. Changes that would require removing a container, replacing a volume, or supplying missing credentials remain manual steps.

## Consequences

The preview can be inspected without applying changes. Automated fixes currently execute through a POSIX shell, so Windows needs a compatible `sh` for confirmed execution. A successful script may leave manual drift for the follow-up check to report.
