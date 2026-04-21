# openclaw-demo — Project Specification

## Overview

A personal markdown notes app with email/password authentication. Users sign in, then create, edit, and delete short markdown notes that are listed with last-updated timestamps.

**Stack:** Full Rust — Rocket (backend API), Yew (frontend SPA), Tauri (desktop wrapper reusing the Yew UI crate).

---

## Architecture

```
┌─────────────────────────────────────────────────┐
│  Tauri Desktop App                               │
│  └── ui crate (Yew components, compiled to WASM)│
│                                                  │
│  Web Browser                                     │
│  └── same ui crate, served as static SPA         │
└────────────────────┬────────────────────────────┘
                     │ HTTP/REST (JSON)
┌────────────────────▼────────────────────────────┐
│  Rocket Backend (REST API)                       │
│  - JWT validation via Supabase Auth              │
│  - CRUD routes for notes                         │
└────────────────────┬────────────────────────────┘
                     │ PostgreSQL
┌────────────────────▼────────────────────────────┐
│  Supabase                                        │
│  - Auth (email + password)                       │
│  - PostgreSQL database (notes table)             │
└─────────────────────────────────────────────────┘
```

---

## Workspaces / Crates

| Crate | Type | Purpose |
|---|---|---|
| `backend` | binary | Rocket REST API server |
| `ui` | lib (WASM) | Yew components shared by web and desktop |
| `desktop` | binary | Tauri app shell wrapping `ui` |

Root `Cargo.toml` declares a workspace with these three members.

---

## Database Schema

### Table: `notes`

```sql
CREATE TABLE notes (
  id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id    UUID        NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
  title      TEXT        NOT NULL DEFAULT '',
  body       TEXT        NOT NULL DEFAULT '',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Row-Level Security: users see only their own notes
ALTER TABLE notes ENABLE ROW LEVEL SECURITY;

CREATE POLICY notes_owner ON notes
  USING (user_id = auth.uid())
  WITH CHECK (user_id = auth.uid());

-- Auto-update updated_at
CREATE OR REPLACE FUNCTION touch_updated_at()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN NEW.updated_at = now(); RETURN NEW; END;
$$;

CREATE TRIGGER notes_updated_at
  BEFORE UPDATE ON notes
  FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
```

---

## Backend API (`backend` crate)

**Runtime:** Rocket 0.5 (async), tokio  
**Auth:** Extract `Authorization: Bearer <supabase_jwt>` header, validate with Supabase JWKS, extract `sub` claim as `user_id`.  
**DB driver:** `sqlx` with `postgres` feature, compile-time query checking.

### Environment Variables

| Variable | Description |
|---|---|
| `DATABASE_URL` | PostgreSQL connection string |
| `SUPABASE_URL` | Supabase project URL (for JWKS endpoint) |
| `SUPABASE_JWT_SECRET` | JWT secret (from Supabase dashboard) |
| `ROCKET_PORT` | Port to listen on (default 8080) |
| `ROCKET_ADDRESS` | Bind address (default 0.0.0.0) |

### Routes

#### `GET /api/health`
- **Auth:** none  
- **Response:** `200 OK` `{"status":"ok"}`

#### `GET /api/notes`
- **Auth:** required  
- **Response:** `200 OK` — array of note summaries, sorted by `updated_at DESC`

```json
[
  {
    "id": "uuid",
    "title": "My note",
    "updated_at": "2024-01-15T10:30:00Z"
  }
]
```

#### `POST /api/notes`
- **Auth:** required  
- **Body:**
```json
{ "title": "string", "body": "string" }
```
- **Response:** `201 Created` — full note object

```json
{
  "id": "uuid",
  "title": "string",
  "body": "string",
  "created_at": "...",
  "updated_at": "..."
}
```

#### `GET /api/notes/<id>`
- **Auth:** required  
- **Response:** `200 OK` — full note object (as above); `404` if not found or wrong user

#### `PUT /api/notes/<id>`
- **Auth:** required  
- **Body:** `{ "title": "string", "body": "string" }`  
- **Response:** `200 OK` — updated full note object; `404` if not found or wrong user

#### `DELETE /api/notes/<id>`
- **Auth:** required  
- **Response:** `204 No Content`; `404` if not found or wrong user

### Auth Guard

A Rocket `FromRequest` guard type `AuthUser` extracts and validates the JWT:
1. Read `Authorization: Bearer <token>` header.
2. Decode and verify signature using the Supabase JWT secret (HS256).
3. Check `exp` claim is in the future.
4. Return `AuthUser { user_id: Uuid }` or `401 Unauthorized`.

All note routes take `auth: AuthUser` as a parameter; `user_id` is passed to every SQL query so users cannot access each other's data (defence-in-depth on top of RLS).

### SQL Safety

All queries use `sqlx::query!` / `sqlx::query_as!` macros with parameterised placeholders — no string interpolation.

---

## Frontend (`ui` crate)

**Framework:** Yew 0.21, compiled to WASM via `trunk` for web and Tauri's frontend bundler for desktop.  
**HTTP:** `gloo-net` for fetch calls.  
**Markdown rendering:** `pulldown-cmark` (compiled to WASM) for a simple preview pane.  
**State management:** Yew contexts + `use_state` hooks — no external state library.

### Pages

#### Login Page (`/`)

Shown when no JWT is in `localStorage`.

- Email input
- Password input
- "Sign in" button → calls `POST https://<SUPABASE_URL>/auth/v1/token?grant_type=password`
- On success: stores `access_token` in `localStorage`, navigates to Notes List.
- On error: inline error message ("Invalid credentials").
- No registration form (users are pre-created or register via Supabase dashboard / a future flow).

#### Notes List Page (`/notes`)

Shown when authenticated.

- Header bar: app name "openclaw-demo" + "Sign out" button (clears `localStorage`, returns to login).
- "New Note" button → navigates to `/notes/new`.
- Scrollable list of note cards, each showing:
  - Title (or `"(untitled)"` if blank)
  - Last updated timestamp, human-friendly (e.g. "3 minutes ago" or formatted date)
  - Click → navigates to `/notes/<id>`

#### Note Editor Page (`/notes/<id>` and `/notes/new`)

Split-pane or tabbed layout:
- Left / Tab 1: **Title** text input + **Body** `<textarea>` (raw markdown)
- Right / Tab 2: **Preview** — rendered markdown HTML from `pulldown-cmark`
- "Save" button → `POST` (new) or `PUT` (existing); on success stays on the page with a brief "Saved" confirmation.
- "Delete" button (existing notes only) → confirmation prompt, then `DELETE`, then redirect to `/notes`.
- "Back" link → `/notes`

### Routing

Use `yew-router` with `BrowserRouter`. Routes:

| Path | Component |
|---|---|
| `/` | `LoginPage` |
| `/notes` | `NotesListPage` |
| `/notes/new` | `NoteEditorPage { id: None }` |
| `/notes/:id` | `NoteEditorPage { id: Some(id) }` |

Unauthenticated access to `/notes*` redirects to `/`.

---

## Desktop App (`desktop` crate)

**Tauri 2.x** wrapping the `ui` crate's WASM output as its frontend.

- No custom Tauri commands needed — all backend calls go directly to the Rocket API over HTTP.
- `VITE_API_BASE_URL` (or equivalent compile-time env var) points to the Rocket backend.
- Window title: "openclaw-demo"
- Single window, resizable, minimum size 800×600.
- The `ui` crate is declared as a workspace dependency; Tauri's build script runs `trunk build` on it.

---

## Security Checklist

- [ ] JWT validated on every authenticated request (signature + expiry)
- [ ] `user_id` from JWT used in every SQL query — users cannot reach other users' notes
- [ ] Row-Level Security enabled on `notes` table as defence-in-depth
- [ ] No secrets in source code — all via environment variables / `.env` (gitignored)
- [ ] All SQL via parameterised `sqlx` queries — no interpolation
- [ ] CORS restricted to the frontend origin in production
- [ ] `Content-Security-Policy` header set on static assets

---

## Testing

- **`cargo test`** in `backend/`: unit tests for JWT guard (mock valid/invalid tokens), and integration tests against a test database for each CRUD route.
- **`cargo clippy -- -D warnings`**: zero warnings across all crates.
- **Smoke test** after deploy: `GET /api/health` returns 200.

---

## Deployment

- Backend: compiled Rocket binary, served behind nginx on `mader.xyz`, proxied as `https://openclaw-demo-users-sign.mader.xyz/api`.
- Frontend: `trunk build --release` output (static files) served by nginx at `https://openclaw-demo-users-sign.mader.xyz/`.
- Desktop: `cargo tauri build` produces installable bundles (`.deb`, `.AppImage` on Linux; `.dmg` on macOS; `.msi` on Windows).
- Secrets injected via systemd `EnvironmentFile` — not committed to repo.

---

## Non-Goals (out of scope)

- User registration UI (users created via Supabase dashboard)
- Sharing notes between users
- File attachments
- OAuth / social login
- Payments
- Mobile app
