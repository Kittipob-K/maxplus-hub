# 03: Meaningful error messages

**What to build:** Update `main.rs` to translate each `ApiError` variant into a human-readable message before writing to `app.error`. The three cases to cover: network unreachable shows "Network error: cannot connect to api.maxplus-ai.cc", 401 Unauthorized shows "Invalid key: authentication failed", and 5xx shows "Server error (NNN): try again later". All existing call sites that set `app.error` from an API error are updated consistently.

**Blocked by:** 01 — Typed API errors

**Status:** ready-for-agent

- [ ] `ApiError::NetworkError` → `"Network error: cannot connect to api.maxplus-ai.cc"`
- [ ] `ApiError::Unauthorized` → `"Invalid key: authentication failed"`
- [ ] `ApiError::ServerError(code)` → `"Server error ({code}): try again later"`
- [ ] `ApiError::Timeout` → `"Request timed out — check your connection"`
- [ ] All four error display sites in `main.rs` (SaveKey, LoadModels, RefreshCredit, startup fetch) use the new messages
- [ ] `cargo build` clean, zero warnings
