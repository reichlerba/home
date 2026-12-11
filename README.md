# Home — Personal Tracking PWA

A personal, cross-platform tracking application built with **SvelteKit, TypeScript, Rust, Cloudflare Workers, and Cloudflare D1**.

The application is designed to provide a modular foundation for personal tracking features, with a mobile-friendly interface intended for Android and iOS.

Note that some code in this project was written by AI, or informed by AI research, and likewise for many project configuration and documentation files. The project author, Benjamin Reichler, however, reviewed all code and made all architectural decisions throughout the project lifetime.

> **Status:** Early development. Project infrastructure is being established; authentication, persistence, and individual application features are under development.

## Architecture

The application is divided into three primary layers:

- **Frontend:** SvelteKit + TypeScript. Handles presentation, navigation, user interaction, and browser APIs.
- **Backend:** Rust running on Cloudflare Workers. Provides the HTTP API, authentication, application services, and database access.
- **Domain:** Rust library containing business rules, domain types, operations, and invariants.

**Cloudflare D1** provides persistent storage and is accessed exclusively through the backend.

```text
                    ┌──────────────────────┐
                    │   Frontend (PWA)     │
                    │   SvelteKit + TS     │
                    └──────────┬───────────┘
                               │ HTTPS API
                               ▼
                    ┌──────────────────────┐
                    │   Backend            │
                    │   Rust Worker        │
                    ├──────────────────────┤
                    │ Routes               │
                    │ Services             │
                    │ Authentication      │
                    │ Database access      │
                    └───────┬──────────────┘
                            │
                 ┌──────────┴──────────┐
                 ▼                     ▼
        ┌─────────────────┐   ┌─────────────────┐
        │  Domain         │   │  Cloudflare D1  │
        │  Rust library   │   │  SQLite database│
        └─────────────────┘   └─────────────────┘
```

### Architectural principles

- The domain layer is independent of HTTP, databases, authentication, and frontend implementations.
- The backend is authoritative for business rules, authorization, and persistent data.
- The frontend communicates with the backend exclusively through its HTTP API.
- The frontend never accesses D1 directly.
- Database queries belong in the backend database layer.
- Business rules belong in the Rust domain layer.
- Features should remain modular and independent where practical.

## Project structure

```text
home/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
│
├── crates/
│   ├── domain/
│   │   └── src/
│   │
│   └── backend/
│       ├── Cargo.toml
│       ├── wrangler.toml
│       └── src/
│           ├── lib.rs
│           ├── auth/
│           ├── database/
│           ├── routes/
│           └── services/
│
├── migrations/
│
├── docs/
│
└── frontend/
    ├── package.json
    ├── package-lock.json
    ├── vite.config.ts
    ├── tsconfig.json
    ├── static/
    └── src/
        ├── routes/
        └── lib/
            ├── features/
            ├── shared/
            │   ├── api/
            │   ├── components/
            │   └── navigation/
            └── state/
```

## Requirements

- Rust toolchain
- Rust WebAssembly target: `wasm32-unknown-unknown`
- Node.js 24+
- npm
- Cloudflare account for Worker and D1 deployment

Install the Rust target if necessary:

```bash
rustup target add wasm32-unknown-unknown
```

## Local development

The frontend and backend run as separate development servers.

### 1. Start the backend

From the repository root:

```bash
cd crates/backend
npx wrangler dev
```

The Worker runs locally at:

```text
http://localhost:8787
```

Wrangler uses local development storage for D1 by default. Local database operations do not automatically modify the remote production database.

### 2. Start the frontend

In a separate terminal:

```bash
cd frontend
npm install
npm run dev
```

The frontend runs at:

```text
http://localhost:5173
```

Vite proxies requests beginning with `/api` to the local Worker.

Frontend code should use the centralized API client rather than accessing the backend through independent `fetch` implementations.

### 3. Frontend checks

From `frontend/`:

```bash
npm run check
npm run build
```

### 4. Rust checks

From the repository root:

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

## Database

Cloudflare D1 is the application's persistent SQLite database.

All database access must occur through the backend.

Database schema changes must be represented by version-controlled SQL migrations in the root `migrations/` directory.

Apply migrations locally:

```bash
cd crates/backend
npx wrangler d1 migrations apply home-db --local
```

Apply migrations to the remote database:

```bash
npx wrangler d1 migrations apply home-db --remote
```

Review migration contents before applying them to production.

## Configuration

### Cloudflare Worker

The Worker configuration is located at:

```text
crates/backend/wrangler.toml
```

It defines the Worker entry point, Rust build command, compatibility settings, and D1 binding.

The D1 binding name must match the name used by the Rust backend.

### Frontend API URL

The frontend uses `VITE_API_BASE_URL` to determine the backend origin.

For local development, leave it unset or empty so Vite's development proxy handles `/api` requests.

For production, configure it to the deployed Worker origin, for example:

```text
https://backend.example.workers.dev
```

This is public configuration, not a secret.

## Deployment

The frontend and backend are deployed independently.

### Backend — Cloudflare Workers

From the repository root:

```bash
cd crates/backend
npx wrangler deploy
```

The Worker is deployed to its configured Cloudflare Workers endpoint.

Apply any pending remote D1 migrations before deploying code that depends on them:

```bash
npx wrangler d1 migrations apply home-db --remote
```

### Frontend — GitHub Pages

The frontend uses SvelteKit's static adapter.

Build locally:

```bash
cd frontend
npm run build
```

The static output is generated in:

```text
frontend/build/
```

GitHub Pages deployment is automated through the workflow in:

```text
.github/workflows/deploy-frontend.yml
```

The workflow configures the repository base path and builds the frontend independently of the backend.

Configure the GitHub Actions repository variable `VITE_API_BASE_URL` with the deployed Worker origin.

The Worker must allow requests from the deployed frontend origin through an appropriate CORS configuration. CORS does not replace backend authentication.

## Security

The frontend is publicly accessible, but application data must remain private.

The intended authentication model uses explicitly authorized devices rather than traditional user accounts.

Planned security requirements include:

- Device enrollment using a server-side enrollment secret.
- Cryptographically secure device tokens.
- Storage of token hashes rather than reusable plaintext tokens.
- Individual device revocation.
- Backend authorization for all protected operations.
- HTTPS for all production API communication.

Never commit:

- Cloudflare API tokens or other credentials.
- Worker secrets or enrollment secrets.
- Device authentication tokens.
- `.env` or `.dev.vars` files containing private values.
- Local Wrangler state or database files.

Use Cloudflare Worker secrets for sensitive backend configuration.

## Development approach

Development proceeds incrementally:

1. **Project foundation:** Establish the Rust workspace, SvelteKit frontend, Worker, D1 binding, local development, and deployment workflows.
2. **Security and infrastructure:** Implement device enrollment, authorization, database access, and migrations.
3. **First complete feature:** Implement one feature end-to-end, including domain logic, persistence, API endpoints, and frontend functionality.
4. **Additional features:** Expand the application using the established architecture.
5. **Refinement:** Improve testing, error handling, notifications, and deployment workflows.

Not every feature needs to involve every layer. Keep implementations as simple as possible while preserving the architectural boundaries.

---

**Guiding principle:** Keep the domain independent, the backend authoritative, the frontend focused on presentation, and infrastructure isolated behind clear interfaces.
