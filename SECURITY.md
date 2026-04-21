# Security Notes

## Known Advisories

### RUSTSEC-2023-0071 — RSA Marvin Attack (medium, 5.9)

- **Crate:** `rsa 0.9.10`
- **Path:** `sqlx 0.8` → `sqlx-mysql` → `rsa`
- **Status:** No fixed upgrade available as of 2026-04-21
- **Impact:** Potential key recovery via timing side-channel during RSA decryption. This project uses PostgreSQL only; `sqlx-mysql` is compiled as a transitive dependency of `sqlx` but its MySQL-specific code is never executed at runtime.
- **Mitigation:** Risk is negligible — no MySQL connection is opened, so the vulnerable RSA code path is never reached. Monitor upstream for a patched release.
