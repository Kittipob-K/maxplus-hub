# 01: Typed API errors

**What to build:** Replace the current `anyhow::bail!` string errors in `api.rs` with a structured `ApiError` enum that distinguishes `Unauthorized`, `ServerError(u16)`, `NetworkError`, and `Timeout`. The main loop and all call sites that currently receive `anyhow::Error` from API calls should be updated to match on `ApiError` variants instead of parsing strings. No visible UI change yet — this is the foundation that lets later tickets show correct messages and decide when to retry.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `ApiError` enum defined in `api.rs` with variants: `Unauthorized`, `ServerError(u16)`, `NetworkError(String)`, `Timeout`
- [ ] `fetch_me` and `fetch_models` return `Result<_, ApiError>` and map HTTP status codes + reqwest error kinds to the correct variant
- [ ] `main.rs` call sites updated to handle `ApiError` (error display can remain the same text for now)
- [ ] `cargo build` clean, zero warnings
