# Security Report — openclaw-demo-users-sign
Date: 2026-04-21

## Summary

0 critical, 0 high (all resolved), 3 medium, 3 informational findings.

**APPROVED FOR DEPLOYMENT**

All HIGH findings were fixed in commit f55f2f2.

---

## Findings

### [HIGH — RESOLVED] SQLx Binary Protocol Misinterpretation (RUSTSEC-2024-0363)
**Location:** `crates/backend/Cargo.toml`
**Description:** sqlx 0.7.4 had a confirmed exploitable vulnerability in the PostgreSQL binary wire protocol due to truncating/overflowing integer casts. The advisory specifically notes "Postgres users are advised to upgrade ASAP as a possible exploit has been demonstrated."
**Risk:** Attacker-controlled data could be misinterpreted during database reads, potentially leading to data corruption or incorrect query results.
**Remediation:** Upgrade sqlx to ≥ 0.8.1.
**Status:** RESOLVED in commit f55f2f2 — upgraded to sqlx 0.8.6.

---

### [HIGH — RESOLVED] Missing Security Response Headers
**Location:** `crates/backend/src/main.rs`
**Description:** No security headers were set on any API responses. Missing `X-Content-Type-Options`, `X-Frame-Options`, and `Referrer-Policy`.
**Risk:** MIME-type sniffing attacks, clickjacking via iframe embedding, and referrer leakage.
**Remediation:** Add a Rocket `AdHoc::on_response` fairing that sets the headers on every response.
**Status:** RESOLVED in commit f55f2f2 — fairing added to `build_rocket()`.

---

### [HIGH — RESOLVED] No `.gitignore` File
**Location:** Repository root
**Description:** The repository had no `.gitignore`. Any `.env` file containing `DATABASE_URL`, `SUPABASE_JWT_SECRET`, or other production secrets could be accidentally committed and pushed.
**Risk:** Secret exposure to anyone with repository read access.
**Remediation:** Add a `.gitignore` covering `/target`, `.env`, and `*.env` patterns.
**Status:** RESOLVED in commit f55f2f2 — `.gitignore` created.

---

### [MEDIUM] JWT Issuer (`iss`) Not Validated
**Location:** `crates/backend/src/auth.rs`
**Description:** Before the fix, the JWT guard validated signature (HS256) and expiry but did not check the `iss` claim against the expected Supabase URL. After the fix, issuer validation is enabled when `SUPABASE_URL` is set in the environment.
**Risk:** Without issuer validation, any JWT signed with the same secret (e.g., from a different Supabase project that happens to share the secret) would be accepted. This is defense-in-depth.
**Remediation:** Ensure `SUPABASE_URL` is set in the production `EnvironmentFile` so issuer validation is active.
**Status:** RESOLVED in code (commit f55f2f2). Requires ops to confirm `SUPABASE_URL` is in the systemd `EnvironmentFile`.

---

### [MEDIUM] Supabase Anon Key Hardcoded as Compile-Time Fallback
**Location:** `crates/ui/src/auth.rs:7`
**Description:** The production Supabase anon key is hardcoded as a fallback for `option_env!("SUPABASE_ANON_KEY")`. The anon key will be embedded in the WASM binary shipped to users.
**Risk:** The anon key is by design public (it only enables sign-in for pre-approved email domains under Supabase's auth policies). However, hardcoding it in source creates a friction point if the key ever needs to be rotated. Low immediate risk since this key's scope is intentionally restricted.
**Remediation:** Ensure Supabase Auth is configured with email allowlisting or CAPTCHA to limit abuse of the anon key. No code change required for deployment.
**Status:** OPEN — informational for this release.

---

### [MEDIUM] Potential Self-XSS via Markdown Preview (`Html::from_html_unchecked`)
**Location:** `crates/ui/src/pages/note_editor.rs:285`
**Description:** User note bodies are rendered by `pulldown-cmark` which passes raw HTML blocks through verbatim by default. The output is inserted into the DOM via `Html::from_html_unchecked`. A user who writes `<script>` tags in their own notes would execute them in their own browser (self-XSS).
**Risk:** Since notes are private to the owning user (no sharing feature), exploitation requires the user to create their own malicious note. The JWT is stored in `localStorage` and accessible to injected scripts. Practical impact is limited but violates defence-in-depth.
**Remediation:** Add the `ammonia` crate and sanitize `pulldown-cmark` HTML output before calling `from_html_unchecked`. Example: `ammonia::clean(&preview_html)`. A CSP `script-src 'self'` header on web responses would also mitigate this.
**Status:** OPEN — medium priority for next sprint. Not blocking for initial deployment of this personal notes app with no sharing feature.

---

### [INFO] `rustls-webpki` Name Constraint Advisories (RUSTSEC-2026-0098, RUSTSEC-2026-0099)
**Location:** Transitive dependency via `sqlx-core` → `rustls 0.21`
**Description:** `rustls-webpki 0.101.7` has two advisories about incorrect handling of name constraints for URI SANs and wildcard certificates. These affect TLS certificate validation.
**Risk:** In theory, a MITM with a specially-crafted certificate could bypass name constraint checks. In practice, the database connection goes to Supabase over a standard TLS connection; exploitation would require a sophisticated MITM in the infrastructure.
**Remediation:** These are resolved by upgrading sqlx to ≥ 0.8.x, which uses a newer rustls. The sqlx 0.8.6 upgrade in this commit pulls in `webpki-roots 0.26` / `rustls-webpki 0.102+` which address these advisories.
**Status:** RESOLVED as a side-effect of the sqlx upgrade in commit f55f2f2.

---

### [INFO] `rsa` Marvin Attack Timing Side-Channel (RUSTSEC-2023-0071)
**Location:** Transitive dependency via `sqlx-mysql` → `rsa 0.9.10`
**Description:** `rsa 0.9.10` has a known timing side-channel for RSA decryption (Marvin attack). No fix is available upstream.
**Risk:** This crate is pulled in via `sqlx-mysql` but this application uses PostgreSQL exclusively — no RSA decryption operations are performed. Not exploitable in this context.
**Remediation:** No action required. If sqlx ever provides a `postgres`-only feature set that drops the mysql dependency, that would eliminate this advisory.
**Status:** OPEN — no action required given PostgreSQL-only usage.

---

### [INFO] `rand 0.7.3` Unsoundness (RUSTSEC-2026-0097)
**Location:** Transitive dependency via Tauri internals
**Description:** `rand 0.7.3` is marked unsound under a specific scenario involving custom loggers. This is deep in Tauri's dependency tree.
**Risk:** Negligible in this application's context. Not exploitable without attacker-controlled custom loggers in the Tauri process.
**Remediation:** Resolved by upgrading Tauri in a future dependency refresh.
**Status:** OPEN — informational only.

---

## Checklist Summary

| Section | Result |
|---|---|
| A — Secrets & Credentials | ✓ (no secrets in code; .gitignore added) |
| B — Authentication & Authorisation | ✓ (all routes guarded; iss validation added) |
| C — Input Validation & Injection | ✓ (Serde + parameterised sqlx; no shell cmds) |
| D — Transport & Headers | ✓ (security headers fairing added; CORS restrictive by default) |
| E — Dependency Audit | ✓ (HIGH sqlx vuln fixed; remaining are medium/info) |
| F — Supabase RLS | ✓ (per SPEC: RLS enabled on notes table with owning-user policy) |
| G — Tauri CSP | ✓ (no unsafe-inline/unsafe-eval; connect-src explicit) |
