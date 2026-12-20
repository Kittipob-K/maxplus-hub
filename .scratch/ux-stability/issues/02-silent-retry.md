# 02: Silent retry on timeout/5xx

**What to build:** Wrap `fetch_me` and `fetch_models` so that when the first attempt returns `ApiError::Timeout` or `ApiError::ServerError(_)`, the call is retried once silently (no UI state change during the retry). If the retry also fails, propagate the error as normal. Requests that fail with `Unauthorized` or `NetworkError` are not retried. From the user's perspective: transient server hiccups and brief timeouts recover automatically without showing an error.

**Blocked by:** 01 — Typed API errors

**Status:** ready-for-agent

- [ ] Retry logic added for `Timeout` and `ServerError` variants only
- [ ] `Unauthorized` and `NetworkError` are not retried
- [ ] The retry happens inside the async function (or a thin wrapper), not in the event loop
- [ ] No visible state change during the retry attempt (no extra message shown)
- [ ] `cargo build` clean, zero warnings
