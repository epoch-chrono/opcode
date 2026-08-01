# ADR-0001 — Record decisions as ADRs

## Status

Accepted

## Context

This is a fork. Every decision taken here either diverges from upstream or will
have to be re-argued the next time upstream is merged in, and the reasoning
behind a divergence is exactly what gets lost first. A fork whose changes are
undocumented decays into a pile of conflicts nobody remembers the reason for.

The security work that prompted this scaffolding is a concrete example: the web
server was hardened in ways that deliberately differ from upstream behaviour
(loopback default, mandatory token). Without a written decision, the next person
to merge upstream sees only a conflict.

## Decision

I record structural decisions as ADRs in this directory, numbered sequentially,
in the format of this file (Status / Context / Decision / Consequences).

An ADR is warranted when a change diverges from upstream, changes the security
posture, or constrains how future work has to be done. Routine bug fixes and
dependency bumps are not ADR material.

## Consequences

- A divergence from upstream carries its rationale in the same PR that
  introduces it.
- Merging upstream becomes a matter of re-reading the relevant ADRs, not
  archaeology through the commit log.
- The ADR directory follows the layout Backstage expects
  (`backstage.io/adr-location`), so this repository can be catalogued the same
  way as the rest of the tooling.
