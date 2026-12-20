# 04: Loading state + Braille spinner

**What to build:** Add a `loading: bool` state to `App` that is true while an API request is in flight, and render an animated Braille dots spinner (frames `⣾⣽⣻⢿⡿⣟⣯⣷`) plus a label like "Validating key…" or "Loading models…" in place of the static "Loading…" text. The spinner appears on the SetupKey screen during key validation (Enter) and on the Credit screen during model fetching (Enter). Animation advances on a periodic tick so the dots visibly rotate while waiting. Spinner is not shown during F5 refresh (out of scope by decision).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `App` gains a `loading: bool` field plus spinner frame state (frame index)
- [ ] SetupKey screen shows spinner + "Validating key…" while validating
- [ ] Credit screen shows spinner + "Loading models…" while fetching models
- [ ] Spinner animation advances via event-loop tick (e.g. 100ms poll timeout producing a tick event)
- [ ] No static "Loading…" text remains
- [ ] `cargo build` clean, zero warnings
