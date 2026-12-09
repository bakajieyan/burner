---
name: burner-internal-comms
description: Write release notes, stakeholder updates (progress, plans, problems), status reports, incident reports and blameless postmortems in consistent formats. Use in Phase 8 (release notes), Phase 10 (incidents) and Phase 11 (postmortems, maintenance announcements) of /burner work.
---

# Internal communications

Write for a reader who was not there: lead with the outcome, use plain words, give dates and owners, and link evidence by artifact or check ID instead of pasting it. Never include secrets, personal data or private hostnames.

## Release notes (Phase 8, `release-notes`)

1. **Headline:** version, date and the one change users will notice most.
2. **Highlights:** two to five user-facing changes, from the `feat` and `fix` commits.
3. **Breaking changes and migration:** what breaks, who is affected, the exact steps; omit the section only when there are none.
4. **Deprecations:** what is deprecated, the replacement and the removal release.
5. **Verification:** the artifact digest, provenance and the release manifest.

## Progress update (3P: progress, plans, problems)

- **Progress:** what shipped since the last update, with evidence IDs.
- **Plans:** what ships next and when.
- **Problems:** blockers, risks and the help needed, each with an owner.

Keep it under a screen; one line per item.

## Status report

Current phase and gate, what passed, what is blocked and why, the next step, and the date of the next report.

## Incident report (Phase 10, `incident-report`)

1. **Summary:** what users saw, when it started and ended, severity.
2. **Impact:** who and how much (requests, users, revenue), measured, not guessed.
3. **Timeline:** timestamped detection, escalation, mitigation and resolution.
4. **Current state:** resolved, mitigated or ongoing, and the next update time.

## Postmortem (Phase 11, `postmortem`)

Blameless: describe systems and decisions, never people's faults.

1. Summary and impact (from the incident report).
2. Root cause and contributing factors, with evidence.
3. What went well, what went poorly, where we got lucky.
4. Action items: each with an owner, a due date and a tracker link; they feed `improvement-backlog` and, once verified, `burner_kb_submit`.

## Maintenance announcement

What changes, when (with time zone), the expected impact and duration, what users must do, and whom to contact.
