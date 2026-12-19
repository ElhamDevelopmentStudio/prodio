# 17: Live HTTP Transport (`reqwest`) & Real Keychain-Backed Connection Tester

**What to build:** Implement a real `reqwest` `HttpTransport` in `prodio-core` / `src-tauri` and replace the placeholder Settings `Test` handler with a real live request using the provider's OS Keychain API key — measuring true latency (ms), Structured Outputs/JSON support, and Vision support with graceful error handling.

**Blocked by:** None

**Status:** ready-for-agent

- [ ] `ReqwestHttpTransport` implements `HttpTransport` with timeouts and clean error mapping
- [ ] `test_provider_connection` Tauri command reads the provider's API key from `OsKeyringStore` (never passing secrets through frontend logs) and runs `test_llm_connection`
- [ ] Settings UI `Test` button invokes the real command, shows skeleton loading state, and displays real latency/JSON/Vision badges or error messages
- [ ] Unit & UI seam tests cover live-compatible probe behavior and graceful error reporting
