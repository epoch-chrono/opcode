# ADR-0004 — CCS profile support

## Status

Accepted

## Context

CCS keeps each Claude account in its own instance directory and launches Claude
Code with `CLAUDE_CONFIG_DIR` pointing at it. opcode built `~/.claude` by hand in
twelve places and read that variable nowhere, so it could not see any profile.

Worse, it could not have inherited one. Three hand-copied `create_command_with_env`
helpers filter the child environment through allowlists, and none of them included
`CLAUDE_CONFIG_DIR`, so launching opcode from a shell that had already chosen a
profile still gave the spawned `claude` the default directory. A selector alone
would have fixed nothing.

The three copies had already drifted from each other before this change: only the
one in `claude_binary.rs` lets the proxy variables through. Patching one and missing
another is not a hypothetical risk here, it is the established failure mode.

## Decision

One module, `claude_config`, resolves the active configuration directory, with the
profile selected in the UI beating `CLAUDE_CONFIG_DIR` beating `~/.claude`. The
selection is stored as a profile name, not a path, so a removed profile falls back
loudly rather than pointing somewhere that no longer exists. All three spawn helpers
set the variable explicitly.

Support is restricted to CCS profiles of type `account` — what `ccs auth list`
reports. API and CLIProxy profiles carry `ANTHROPIC_AUTH_TOKEN`; covering them would
mean parsing unstructured output and handling credentials inside opcode, and account
profiles need neither. `instance_path` from the JSON listing is the whole of what is
required.

**Binary discovery does not follow the configuration directory.** `claude_binary.rs`
looks for `~/.claude/local/claude`. No CCS instance directory contains a
`local/claude`, so pointing discovery at the active profile would search where the
binary is never installed and would break it for anyone using the local installer.

**The web binary gets no selector.** It resolves from the environment and nothing
else. Letting a remote client choose a profile is letting it choose which credentials
to spend, which the threat model in ADR-0002 does not permit. Whoever starts the
server fixes the identity it runs under. The frontend gates on the environment rather
than on the request failing: the commands are not registered in web mode, so a call
would 404 and hide the selector anyway, but a failed round-trip is not an enforced
boundary.

Switching is refused while a session is running, in the command and not only in the
UI. Already-spawned processes keep the environment they were given.

## Consequences

- Anyone not using CCS sees no change: no `ccs` on `PATH` means no selector and the
  same `~/.claude` as before.
- The session namespace is now partitioned per profile as well as per project, so
  finding a conversation without knowing its profile got harder. Tracked as
  [#5](https://github.com/epoch-chrono/opcode/issues/5), which also records why a
  cross-profile finder may list across profiles but must never resume across them.
- Adding API or CLIProxy profile support later means handling credentials in process.
  The environment-value logging in `claude_binary.rs` was removed as part of this
  change — it printed `HTTP_PROXY` and `HTTPS_PROXY` values at `info` level, and
  proxy URLs routinely carry credentials as `user:pass@host`. That is a precondition
  for any future credential handling, not an invitation to it.
- The same logging pattern survives in `commands/proxy.rs`, which this change does
  not touch. It is a pre-existing issue inherited from upstream and is being handled
  through the private channel in `SECURITY.md`, not a public issue.
- This diverges from upstream. An upstream merge that touches any spawn allowlist or
  any `~/.claude` construction has to be read against this ADR.
