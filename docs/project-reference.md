# Project Reference

## 1. Project Overview

Home is a modular personal tracking application built with:

- **Frontend:** SvelteKit, Svelte 5, and TypeScript
- **Backend:** Rust running as a Cloudflare Worker
- **Domain:** A Rust crate containing infrastructure-independent business rules
- **Database:** Cloudflare D1
- **Hosting:** Static frontend deployment through GitHub Pages

The frontend is a PWA intended for Android and iOS.

The backend is authoritative for application data. The frontend communicates with it through the documented HTTP API. The frontend must never access D1 directly.

The application supports multiple explicitly enrolled devices. All authorized devices access the same shared application data. Device IDs identify the device that made a request or recorded an event; they do not partition the application into separate user datasets.

## 2. Repository Structure

```text
home/
├── .cargo/
├── .github/
│   └── workflows/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── migrations/
│   ├── 0001_create_devices.sql
│   └── 0002_create_injections.sql
├── docs/
│   ├── architecture.md
│   ├── api.md
│   ├── database.md
│   └── project-reference.md
├── crates/
│   ├── domain/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── common/
│   │       │   ├── mod.rs
│   │       │   └── errors.rs
│   │       ├── inject/
│   │       │   ├── mod.rs
│   │       │   ├── state.rs
│   │       │   └── operations.rs
│   │       └── grocery/
│   └── backend/
│       ├── Cargo.toml
│       ├── wrangler.toml
│       └── src/
│           ├── lib.rs
│           ├── auth/
│           │   └── mod.rs
│           ├── database/
│           │   ├── mod.rs
│           │   └── inject.rs
│           ├── services/
│           │   ├── mod.rs
│           │   ├── device.rs
│           │   ├── grocery.rs
│           │   └── inject.rs
│           └── routes/
│               ├── mod.rs
│               ├── grocery.rs
│               └── inject.rs
└── frontend/
    ├── package.json
    ├── package-lock.json
    ├── vite.config.ts
    ├── tsconfig.json
    └── src/
        ├── app.html
        ├── app.d.ts
        ├── routes/
        │   ├── +layout.svelte
        │   ├── +layout.ts
        │   ├── +page.svelte
        │   ├── inject/
        │   │   └── +page.svelte
        │   ├── grocery/
        │   │   └── +page.svelte
        │   └── settings/
        │       └── +page.svelte
        └── lib/
            ├── features/
            │   └── inject/
            │       ├── api.ts
            │       ├── types.ts
            │       └── InjectionPage.svelte
            └── shared/
                ├── api/
                │   ├── client.ts
                │   ├── device-token.ts
                │   ├── devices.ts
                │   ├── errors.ts
                │   └── health.ts
                ├── components/
                │   └── BackendHealth.svelte
                └── navigation/
                    └── NavigationIsland.svelte
```

Generated build output, local environment files, Wrangler state, and `node_modules` are intentionally excluded from this tree.

## 3. Layer Responsibilities

### 3.1 Domain

Location: `crates/domain/src/`

The domain crate contains:
- Domain entities and validated types.
- Business rules and invariants.
- Pure calculations and operations.
- Domain-specific errors.

It must not depend on:
- Cloudflare Workers.
- D1 or SQL.
- HTTP.
- Device authentication.
- Browser or operating-system APIs.
- Frontend code.

The domain is responsible for deciding what the recommended next injection should be. It is not responsible for persisting history or decrementing pen inventory.

### 3.2 Backend

Location: `crates/backend/src/`

The backend is deployed as a Cloudflare Worker.

#### `auth/`

Contains device authentication:
- Enrollment-secret validation.
- Secure device-token generation.
- Device-token hashing.
- Bearer-token extraction.
- Active-device authentication.

Plaintext device tokens are not stored in D1.

#### `database/`

Contains all SQL and D1 persistence operations.

- `database/mod.rs`: Shared database functions and device persistence.
- `database/inject.rs`: Injection history, settings, inventory, and atomic injection recording.

SQL must not appear in route, service, domain, or frontend modules.

#### `services/`

Coordinates domain operations and persistence.

- `services/device.rs`: Device enrollment, listing, and revocation.
- `services/inject.rs`: Injection state loading, domain conversion, scheduling, recording, inventory adjustment, settings updates, and reminder updates.
- `services/grocery.rs`: Reserved for grocery application operations.

Services must use the domain crate for business rules. They must not duplicate scheduling logic or contain SQL.

#### `routes/`

Defines HTTP endpoints and converts requests and service outcomes into HTTP responses.

- `routes/mod.rs`: Central dispatcher, CORS, shared authentication helper, shared JSON error helper, and existing device routes.
- `routes/inject.rs`: Injection endpoint handlers.
- `routes/grocery.rs`: Reserved for grocery routes.

Routes authenticate protected requests and call services. They must not access D1 directly.

### 3.3 Frontend

Location: `frontend/src/`

The frontend is a static SvelteKit application.

#### `routes/`

Contains thin SvelteKit route entry points and the persistent application layout.

- `+layout.svelte`: Persistent application shell, backend status, and navigation.
- `inject/+page.svelte`: Renders the Injection feature.
- `grocery/+page.svelte`: Grocery route.
- `settings/+page.svelte`: Settings route.

Substantial feature-specific logic belongs in `lib/features/`, not in route files.

#### `lib/features/`

Contains feature-specific frontend functionality.

The Injection feature is located in `lib/features/inject/`:

- `types.ts`: TypeScript representations of Injection API requests and responses.
- `api.ts`: Injection-specific API operations using the shared API client.
- `InjectionPage.svelte`: Injection presentation and user interaction.

Feature-specific state and presentation should remain within the feature unless another feature genuinely needs the same functionality.

#### `lib/shared/api/`

Contains the centralized HTTP API client and shared API functionality.

- `client.ts`: Base URL, authentication headers, request execution, and common HTTP behavior.
- `device-token.ts`: Local device-token storage.
- `devices.ts`: Device management API operations.
- `errors.ts`: Shared API error representation.
- `health.ts`: Backend health API operation.

Feature API modules must use this client instead of implementing their own HTTP communication.

#### `lib/shared/components/`

Contains reusable components used by multiple features.

#### `lib/shared/navigation/`

Contains the persistent navigation UI.

The root layout renders the navigation component so it remains available while navigating between feature routes.

## 4. Injection Feature

### 4.1 Domain Responsibilities

Location: `crates/domain/src/inject/`

- `state.rs`: `Side`, `LocalDate`, `LocalTime`, `Injection`, `InjectionSettings`, and `Recommendation`.
- `operations.rs`: Recommendation calculation and side alternation.

Scheduling rules:

1. The default interval is 14 calendar days.
2. The default reminder time is 16:00 local time.
3. With no injection history, the recommendation is tomorrow at the configured reminder time, on the left side.
4. With history, the next side is opposite the most recent injection side.
5. The next date is calculated from the most recent actual injection date.
6. An injection before 04:00 local time uses the preceding calendar date as its scheduling base.
7. Exactly 04:00 does not use the late-night adjustment.
8. Calendar arithmetic is used rather than adding a fixed number of seconds.

The domain does not know about pen inventory. Inventory is a persistence/application concern.

### 4.2 Database Responsibilities

Location: `crates/backend/src/database/inject.rs`

The database layer owns:
- Loading the most recent injection history.
- Loading the singleton settings row.
- Loading the singleton inventory row.
- Recording an injection atomically.
- Decrementing inventory when it is positive.
- Adding or removing pens.
- Updating interval and configured reminder time.
- Setting and clearing the manual reminder override.

The application has one shared injection history, one settings row, and one inventory row. These are not partitioned by device ID.

### 4.3 Atomic Recording

Recording an injection uses a D1 batch.

The batch inserts the event, decrements inventory only if the count is positive, records whether the decrement occurred, clears the manual reminder override, and marks internal processing complete.

An injection is still recorded when inventory is zero. Inventory remains zero, and the API returns an inventory warning.

The request ID is an idempotency key. Retrying an identical request must not duplicate the event or decrement inventory again.

### 4.4 Reminder Semantics

Two concepts must remain separate:

- `recommended_next`: Calculated from actual injection history and configured settings.
- `scheduled_reminder`: The date/time the user currently wants the reminder to use.

A manual override changes the scheduled date/time only. It does not change the recommended side or recommendation date.

Recording a new injection clears the manual override.

Changing the interval or configured reminder time does not clear a manual override.

Clearing the override makes the scheduled reminder follow the recommendation.

### 4.5 Backend API

All endpoints require an authenticated device token except the existing public health and enrollment endpoints.

- `GET /api/injections?today=YYYY-MM-DD`
- `POST /api/injections`
- `PUT /api/injections/settings`
- `PUT /api/injections/reminder`
- `DELETE /api/injections/reminder`
- `POST /api/injections/inventory/adjust`

The requesting phone supplies its local date for state reads. Injection recording includes UTC milliseconds, local date, local time, time-zone identifier, side, and request ID.

Both authorized devices receive and modify the same feature data.

See `docs/api.md` for complete request and response contracts.

## 5. Database and Migration Conventions

All schema changes must be represented by version-controlled SQL migrations under `migrations/`.

Current migrations:

- `0001_create_devices.sql`: Device enrollment and authentication data.
- `0002_create_injections.sql`: Shared injection history, settings, and inventory.

Migrations are immutable after being applied.

Apply migrations locally before testing new database functionality. Apply remote migrations before deploying Worker code that depends on them.

See `docs/database.md` for schema details and database conventions.

## 6. Important Interfaces

### 6.1 Domain

The Injection domain exposes:

- `Side::parse(value)`
- `Side::opposite()`
- `Side::as_str()`
- `LocalDate::parse(value)`
- `LocalDate::checked_add_days(days)`
- `LocalDate::previous_day()`
- `LocalTime::parse(value)`
- `InjectionSettings::new(interval_days, reminder_time)`
- `calculate_recommendation(last_injection, today, settings)`
- `calculate_after_injection(injection, settings)`

`calculate_after_injection` calculates a recommendation only. It does not access or modify inventory.

### 6.2 Database

The Injection database module exposes:

- `load_state(env)`
- `record_injection(env, device_id, input)`
- `adjust_inventory(env, delta)`
- `update_settings(env, interval_days, reminder_time)`
- `set_reminder_override(env, date, time)`
- `clear_reminder_override(env)`

`record_injection` returns whether the event decremented inventory. It does not reject an actual injection because the tracked inventory is zero.

### 6.3 Services

The Injection service exposes:

- `get_state(env, today)`
- `record_injection(env, device_id, input)`
- `adjust_inventory(env, delta)`
- `update_settings(env, interval_days, reminder_time)`
- `set_reminder(env, date, time)`
- `reset_reminder(env)`

Services convert database records to domain values and return feature-level responses.

### 6.4 Routes

The Injection route module exposes handlers used by the central dispatcher:

- `handle_get`
- `handle_record`
- `handle_update_settings`
- `handle_set_reminder`
- `handle_clear_reminder`
- `handle_adjust_inventory`

Authentication and JSON error response helpers are shared through the parent routes module.

## 7. Configuration

### 7.1 Worker

Configuration file: `crates/backend/wrangler.toml`

- Worker name: `backend`
- D1 binding: `database`
- D1 database name: `home-db`
- Migration directory: `../../migrations`

The Worker uses the server-side `DEVICE_ENROLLMENT_SECRET` secret for device enrollment.

Never put the enrollment secret or device tokens in frontend configuration.

### 7.2 Frontend

Configuration files:
- `frontend/vite.config.ts`
- `frontend/package.json`
- `frontend/tsconfig.json`

The frontend uses a configurable production base path because GitHub Pages hosts the application below `/home`.

Local Vite development proxies `/api` to the local Worker at `http://127.0.0.1:8787`.

Never commit `.env.local`, `.dev.vars`, or other local secret-bearing files.

## 8. Development Commands

### Rust

From the repository root:

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

### Frontend

```bash
cd frontend
npm run check
npm run build
```

### Local Worker

```bash
cd crates/backend
npx wrangler dev
```

### Local database migrations

```bash
cd crates/backend
npx wrangler d1 migrations apply home-db --local
```

### Remote database migrations

```bash
cd crates/backend
npx wrangler d1 migrations apply home-db --remote
```

Apply remote migrations before deploying Worker code that depends on them.

## 9. Current Implementation Status

Keep this section synchronized with the actual repository.

- Phase 1: Rust workspace, SvelteKit frontend, Worker, D1 binding, and deployment foundation.
- Phase 2: Device enrollment, token authentication, revocation, and database infrastructure.
- Phase 3: Injection domain, persistence, API, and frontend feature.
- Notification delivery: Planned follow-up integration.
- Additional features: Grocery and other application modules remain separate feature work.

Do not describe a feature as complete until its implementation and tests have actually passed.

## 10. Future Notification Integration

Reminder data is already separated from notification delivery.

The current Injection feature persists the shared schedule and exposes it through the API. It does not yet guarantee closed-app notification delivery.

Notification delivery should be implemented behind a platform-specific integration so the domain and scheduling logic do not depend on browser or operating-system APIs.

The future implementation may add:
- Per-device push subscriptions.
- Per-device timezone tracking.
- Worker scheduled checks or another delivery mechanism.
- Service-worker push handling for supported PWA installations.
- Native local-notification support if required.

Each device should schedule or receive notifications independently while reading the same shared reminder date/time.

A phone's current timezone should be refreshed when the app resumes and used when updating that phone's notification schedule. Do not assume a closed PWA can detect travel or timezone changes immediately.

## 11. Architectural Rules

- Keep domain logic independent of infrastructure.
- Keep all SQL inside backend database modules.
- Keep application coordination inside backend services.
- Keep HTTP handling inside backend routes.
- Authenticate every endpoint that accesses private application data.
- Keep shared feature data independent of device identity.
- Keep feature-specific frontend logic inside its feature directory.
- Use the shared frontend API client.
- Keep recommendations separate from manual reminder overrides.
- Keep actual injection history separate from derived state.
- Use atomic database operations for related writes.
- Do not reject actual history recording because tracked inventory is zero.
- Use migrations for every schema change.
- Keep API, database, architecture, and project-reference documentation synchronized.

Prefer the simplest implementation that preserves these boundaries. Do not introduce new crates, global state frameworks, generic feature systems, or abstractions without a concrete need.
