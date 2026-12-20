# ADR 0002 — OpenCode Integration and Launch Strategy

**Date:** 2024-01-01  
**Status:** Accepted

## Context

After the user selects a model in maxplus-hub, the app must configure OpenCode to
use that model via the MaxPlus API and hand off control to the user's preferred
OpenCode interface.  Three concerns needed decisions:

1. How to tell OpenCode which model and provider to use.
2. How to deliver the API key to OpenCode without storing it as plaintext in a
   shared project file.
3. Which OpenCode executable to spawn, and how.

## Decision

### Provider configuration

Write a project-level `opencode.json` in the user's current working directory
using the OpenAI-compatible custom provider format:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "providers": {
    "maxplus": {
      "name": "MaxPlus",
      "package": "@opencode/ai/providers/openai-compatible",
      "settings": {
        "baseURL": "https://api.maxplus-ai.cc/v1",
        "apiKey": "{file:~/.config/maxplus-hub/apikey}"
      },
      "models": {
        "<selected-model-id>": { "name": "<display-name>" }
      }
    }
  },
  "model": "maxplus/<selected-model-id>"
}
```

Only the user-selected model is injected; no bulk discovery is passed to
OpenCode.  If `opencode.json` already exists it is merged (providers.maxplus
and model are overwritten; other keys are preserved).

### API key delivery

The raw key is written to `~/.config/maxplus-hub/apikey` (a file we already own
in maxplus-hub's config directory).  The opencode.json `{file:...}` substitution
reads it at OpenCode startup.  This keeps the key out of the project-level JSON
(which the user might commit) and out of process environment dumps.

For the CLI `--standalone` spawn we also set `MAXPLUS_API_KEY` in the child
environment as belt-and-braces for future `env: [...]` credential resolution.

### Launch target

The user chooses every time from the Confirm/Launch screen:

- **c — CLI TUI**: `opencode --standalone <cwd>`.  `--standalone` starts a
  private server for this session so the MAXPLUS_API_KEY env var and the fresh
  project config are both picked up immediately.
- **d — Desktop app**: `open -a "OpenCode Desktop" <cwd>` on macOS;
  `opencode-desktop <cwd>` on other platforms.  Because macOS Launch Services
  does not forward env vars, the Desktop path relies solely on the
  `{file:~/.config/maxplus-hub/apikey}` substitution.

After spawning, maxplus-hub calls `std::process::exit(0)` — no background
process remains.

### Model persistence

The selected model id is saved to `~/.config/maxplus-hub/config.toml`
(`selected_model` field) so future launches default to the right model without
requiring re-selection.

## Alternatives considered

| Option | Rejected because |
|--------|-----------------|
| Inject via global `~/.config/opencode/config.jsonc` | Would affect all OpenCode sessions; project config is scoped to cwd. |
| Hardcode key in opencode.json | Key may be committed accidentally; file-based indirection is safer. |
| Pass `--model` CLI flag | The flag only exists for `opencode run` / `opencode mini`, not the full TUI. |
| Shared server mode (no `--standalone`) | Env vars set at CLI spawn time don't reach a server that is already running. |
| List all discovered models in opencode.json | Unnecessary; OpenCode performs its own model discovery.  Injecting only the selected model keeps the config minimal. |

## Consequences

- Each project where the user launches from maxplus-hub gets an `opencode.json`
  created or updated in its root.  Users should add `opencode.json` to
  `.gitignore` if the project is public (documented in README).
- The apikey file at `~/.config/maxplus-hub/apikey` is chmod-default (readable
  by the user only on most systems); no additional hardening is applied in this
  phase.
- Desktop app launch on macOS is best-effort: if the app bundle name differs
  from "OpenCode Desktop" the error is printed to stderr and the process exits 1.
