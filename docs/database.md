# Database Documentation

## 1. Purpose and Architecture

The application uses **Cloudflare D1**, a managed SQL database based on SQLite, for persistent application data.

The database is accessed exclusively through the Rust backend running as a Cloudflare Worker. The frontend must never connect directly to D1 or contain database credentials.

The intended data flow is:

```text
Frontend (SvelteKit / TypeScript)
              |
              | HTTPS API requests
              v
Backend routes
              |
              v
Backend services
              |
              +------> Domain crate
              |
              v
Backend database layer
              |
              | D1 queries
              v
Cloudflare D1
```

Each layer has a distinct responsibility:

- **Frontend:** Displays data and sends user actions through the API.
- **Routes:** Handle HTTP requests, authentication, request validation, and responses.
- **Services:** Coordinate application operations, domain logic, and persistence.
- **Domain:** Defines application concepts, business rules, and invariants independently of infrastructure.
- **Database layer:** Executes SQL, retrieves and persists records, and converts database representations into appropriate application or domain types.
- **D1:** Stores persistent records and enforces database-level constraints.

Database implementation details must remain inside `crates/backend/src/database/`. Routes, services, domain modules, and frontend code should not execute SQL directly.

The database schema and domain model should correspond conceptually, but they do not need to have identical structures. Database-specific records should be converted into appropriate domain types rather than allowing SQL-oriented representations to spread throughout the application.

See `docs/architecture.md` for the broader architectural rules and `docs/api.md` for the public HTTP interface.

---

## 2. Database Design Principles

The database should remain simple, normalized where appropriate, and organized around persistent application concepts rather than screens or components.

Follow these principles when extending it:

1. **Persist meaningful information.** Store records that represent actual application events or state that cannot be reliably reconstructed.
2. **Prefer history over destructive overwrites.** When an event has lasting significance, preserve it as a record rather than only updating a summary of the latest state.
3. **Avoid redundant data.** Do not store values that can be reliably derived from existing records unless there is a concrete performance or consistency reason.
4. **Enforce integrity in the database.** Use `NOT NULL`, `UNIQUE`, `CHECK`, foreign-key constraints, and appropriate indexes where they represent real invariants.
5. **Keep business rules in the domain.** SQL constraints protect stored data, but application behavior and business invariants belong in the Rust domain layer.
6. **Keep persistence behind the backend.** Only backend database modules should know about SQL, D1 bindings, and database-specific representations.
7. **Use migrations for every schema change.** Never rely on manually editing a deployed database schema.
8. **Avoid premature abstraction.** Do not introduce generic repositories, query frameworks, or a database abstraction layer without an actual need.

The goal is not to design every future table in advance. Add the smallest schema that correctly supports each feature as it is implemented.

---

## 3. Current Database Schema

The initial migration is:

`migrations/0001_create_devices.sql`

It creates the `devices` table, which stores authorized devices that may access the application's private data.

### 3.1 `devices`

| Column | Type | Constraints | Purpose |
|---|---|---|---|
| `device_id` | INTEGER | Primary key, autoincrement | Unique device identifier |
| `device_name` | TEXT | NOT NULL, length 1–40 | User-provided device name |
| `token_hash` | TEXT | NOT NULL, UNIQUE, length 64 | SHA-256 hash of the device's authentication token |
| `created_at` | TEXT | NOT NULL, defaults to `CURRENT_TIMESTAMP` | Time the device was enrolled |
| `last_used_at` | TEXT | Nullable | Most recent successful authenticated request |
| `revoked_at` | TEXT | Nullable | Time the device was revoked |

An index exists on `revoked_at`:

`idx_devices_revoked_at`

This supports queries that need to distinguish active devices from revoked devices.

### 3.2 Device lifecycle

A device is considered **active** when:

```sql
revoked_at IS NULL
```

A device is considered **revoked** when:

```sql
revoked_at IS NOT NULL
```

Revocation is represented by setting `revoked_at`, not by deleting the row.

This preserves useful information about previously authorized devices and ensures that a revoked device's token cannot authenticate again.

The database stores only the token hash, never the reusable plaintext token. The plaintext token is returned once during enrollment and stored locally by the frontend.

The backend hashes a presented token and compares it against the stored hash when authenticating a request.

The enrollment secret is not stored in this table. It is kept in Cloudflare Worker secrets for production and a local `.dev.vars` file for development.

### 3.3 Device limit

The backend currently defines a maximum number of active devices in its device service.

This is an application-level policy, not a separate database entity. The insertion query checks the active-device count and inserts the new device in one SQL statement, avoiding a separate count-then-insert sequence.

The limit should be changed in the service layer rather than duplicated across frontend code and database configuration.

### 3.4 Database-specific considerations

- `device_id` is an internal database identifier. It should not be treated as a secret or an authentication credential.
- `created_at`, `last_used_at`, and `revoked_at` are database timestamps represented as text.
- Database timestamps should be treated consistently as UTC. Convert them to appropriate domain or presentation types when necessary.
- The database must never store plaintext device tokens or the enrollment secret.
- Device-list API responses must not expose `token_hash`.

---

## 4. Planned Application Data

The `devices` table is infrastructure for authentication. It is not the application's actual tracking data.

As application features are implemented, their persistent data should be added in feature-specific tables. A table should exist because a feature needs persistent information, not merely because a GUI page exists.

### 4.1 Injection tracking

The injection feature should be the first complete application feature implemented against D1.

The preferred design is to store **individual injection events** as historical records. The most recent injection and current injection side can then be derived from that history.

A likely starting table is:

#### `injections` (planned)

The table should represent an injection that actually occurred.

Its eventual fields will likely include:

- A unique injection identifier.
- The date and time the injection occurred.
- The injection site or side, if the application needs to track it.
- Any other information that is genuinely part of an injection record.

The exact schema should be decided when the injection domain model and its requirements are implemented. Do not add speculative columns before their meaning and validation rules are established.

An injection history allows the application to derive information such as:

- The most recent injection.
- Which side should be used next.
- The time elapsed since the previous injection.
- Whether an injection is overdue relative to the configured schedule.

The frontend may display these values, but the backend should retrieve the necessary records and use the domain logic to calculate authoritative results.

#### Injection settings and inventory

The application also needs to represent configuration such as the intended interval between injections and the number of pens remaining.

These values are conceptually different from historical injection events:

- The injection history records what happened.
- Configuration records describe how the user wants the application to behave.
- Inventory records or adjustments describe changes in available supplies.

Start with the simplest representation that supports the actual feature requirements. For example, a small settings record may be sufficient for the injection interval, while a pen count may initially be stored as a current value.

If inventory history, refill tracking, or auditing becomes necessary, introduce an event or adjustment table at that point. Do not build an inventory ledger preemptively if a simple, validated count is sufficient.

Avoid storing a `last_injection` value separately if it can be derived reliably from the injection history. Maintaining both independently would create two sources of truth that could disagree.

### 4.2 Grocery tracking

The grocery feature should have its own database structures only when its persistence requirements are implemented.

Possible concepts include grocery lists and grocery items, but the exact schema depends on the feature's actual behavior.

Keep grocery data separate from injection data. Do not create a universal table for unrelated feature records merely to reduce the number of tables.

### 4.3 Shared application data

Only introduce shared tables when multiple features genuinely need the same persistent concept.

Do not add user, account, or tenant tables solely to prepare for hypothetical future requirements. The current application uses explicitly authorized devices to access one private application dataset; it does not require traditional user accounts.

If the application's access model changes in the future, revisit the schema and authorization model deliberately rather than adding unused ownership columns now.

---

## 5. Migrations and Schema Evolution

All database schema changes must be version-controlled migrations in the root `migrations/` directory.

The Cloudflare Worker is configured to use that directory through its D1 migration configuration.

Migrations are applied in order and should be treated as permanent historical changes.

### 5.1 Migration naming

Use sequential, descriptive filenames:

```text
migrations/
    0001_create_devices.sql
    0002_create_injections.sql
    0003_add_injection_settings.sql
```

The names above after `0001` are examples of possible future migrations, not existing files.

### 5.2 Migration rules

- Never modify an already-applied migration to change a deployed schema.
- Add a new migration for every subsequent schema change.
- Keep each migration focused on one logical change.
- Include appropriate constraints and indexes when creating tables.
- Consider existing data when changing or removing columns.
- Use explicit data migrations when existing records need transformation.
- Test migrations against a local D1 database before applying them remotely.
- Do not manually alter the production schema outside the migration process.

For a new feature, determine its persistence requirements before writing the migration. The domain model, database schema, and API contract should be designed together, while remaining separate representations with separate responsibilities.

### 5.3 Applying migrations

From `crates/backend/`, use Wrangler:

Local database:

```bash
npx wrangler d1 migrations apply home-db --local
```

Remote database:

```bash
npx wrangler d1 migrations apply home-db --remote
```

Inspect migration status with:

```bash
npx wrangler d1 migrations list home-db --local
npx wrangler d1 migrations list home-db --remote
```

Always verify the target before applying migrations. Local and remote D1 databases are separate environments.

---

## Injection Persistence

### Shared Data Model

The Injection feature uses shared application data.

All authorized devices access the same:
- Injection history.
- Injection settings.
- Pen inventory.
- Manual reminder override.

There is no per-device partition of Injection data.

Device IDs are stored only as audit metadata, identifying which device
recorded an injection. Device authentication does not select a separate
Injection dataset.

### Tables

#### injections

Stores historical injection events.

Each event contains:
- `injection_id`: Database-generated primary key.
- `request_id`: Unique client-generated idempotency key.
- `occurred_at_utc_ms`: Actual injection instant as Unix epoch milliseconds.
- `local_date`: Local calendar date at the time of injection.
- `local_time`: Local clock time at the time of injection.
- `time_zone`: IANA timezone identifier supplied by the phone.
- `side`: `left` or `right`.
- `created_by_device_id`: Device that recorded the event.
- `post_process_pending`: Internal marker used by the atomic recording batch.
- `inventory_decremented`: Internal marker indicating whether this event
  actually decremented inventory.

The internal processing columns must not be exposed through the API.

The history is append-only through the normal application API. The application
does not edit or delete an actual injection event.

`request_id` is unique and provides retry safety. Repeating the same request
must not create another event or decrement inventory again. Reusing the same
request ID with different event data is a conflict.

#### injection_settings

Contains one application-wide settings row, identified by `id = 1`.

Fields:
- `interval_days`: Recommended interval in calendar days; defaults to 14.
- `reminder_time`: Configured local reminder time; defaults to `16:00`.
- `override_date`: Optional manual reminder date.
- `override_time`: Optional manual reminder time.

The override date and time must either both be present or both be NULL.

The calculated recommendation is not persisted. It is derived from the latest
injection and the configured settings.

A manual reminder override is independent of the calculated recommendation.
Recording a new injection clears the override. Updating the interval or
configured reminder time does not clear it.

#### injection_inventory

Contains one application-wide inventory row, identified by `id = 1`.

`pens_remaining` is an integer between 0 and 65535, inclusive. It defaults to 3.

Positive inventory adjustments add pens. Negative adjustments remove pens.
The database performs the adjustment conditionally so the count cannot become
negative or exceed the supported range.

### Recording an Injection Atomically

Recording an injection must use a single D1 batch.

The batch:
1. Inserts the event if its request ID is new.
2. Decrements inventory only if the count is greater than zero.
3. Records whether this event actually decremented inventory.
4. Clears the manual reminder override for a newly inserted event.
5. Marks the event's internal post-processing as complete.

D1 executes the batch statements in order within one transaction. If a
statement fails, the complete batch is rolled back.

An actual injection must still be recorded when `pens_remaining` is zero.
In that case, inventory remains zero and the event records that it did not
decrement inventory. The API reports an inventory warning; it does not reject
the injection.

The unique request ID and internal processing marker make retries safe.
A duplicate request does not decrement inventory or clear a later reminder
override.

### Read Consistency

Loading Injection state uses a D1 session anchored with `first-primary`.
Settings, inventory, and history are read sequentially through that session.

This avoids constructing a feature response from unrelated, potentially
stale database reads.

### Database Access Boundary

All SQL for Injection persistence belongs in:

`crates/backend/src/database/inject.rs`

Services must call database functions rather than execute SQL directly.
Routes must call services rather than access D1 directly.
The domain crate must not depend on D1 or database-specific records.

### Migration

The Injection schema is introduced by:

`migrations/0002_create_injections.sql`

Migrations are immutable after they have been applied to a database. Future
schema changes must use a new migration.

Apply the local migration before testing the feature. Apply the remote
migration before deploying Worker code that depends on it.

---

## 6. Implementing Database Access

Database access belongs in `crates/backend/src/database/`.

Organize database code by feature or persistent concept as the project grows. The current `database/mod.rs` can contain the small amount of shared database functionality, but it should not become a large file containing every feature's SQL.

A possible future organization is:

```text
crates/backend/src/database/
    mod.rs
    devices.rs
    inject.rs
    grocery.rs
```

Only create these modules when their responsibilities justify them.

### 6.1 Database function responsibilities

Database functions should:

- Accept the data needed for a specific persistence operation.
- Execute parameterized SQL statements.
- Return useful records or operation results.
- Convert D1 errors into appropriate backend errors.
- Avoid implementing domain business rules.
- Avoid returning database-specific types to unrelated layers.

Prefer focused functions such as:

```rust
create_injection(...)
find_injection(...)
list_injections(...)
update_injection(...)
delete_injection(...)
```

These are illustrative names, not a requirement to implement every operation.

Use the operations a feature actually needs. Do not create unused CRUD functions simply for symmetry.

### 6.2 Parameterized queries

Always bind user-provided values as SQL parameters.

Do not build SQL statements by interpolating user input into query strings.

For example:

```rust
db.prepare(
    "SELECT device_id FROM devices WHERE token_hash = ?1"
)
.bind(&[token_hash_value])?
.first::<i64>(Some("device_id"))
.await
```

This keeps data separate from SQL syntax and avoids SQL injection.

### 6.3 Database records and domain types

Database records are persistence representations. They should not automatically become domain types.

For example, a database record may contain:

- An integer primary key.
- A timestamp represented as a string.
- Nullable database columns.

The domain may instead use a dedicated identifier type, a validated timestamp representation, and explicit optional state.

Convert between these representations at the database or service boundary as appropriate.

Do not make the domain crate depend on D1, SQL, or backend-specific types.

### 6.4 Atomic operations

Operations that modify related data must be atomic when necessary to prevent inconsistent state.

Prefer a single SQL statement when it can correctly enforce the operation. Use a transaction when multiple statements must succeed or fail together.

For example, inventory adjustments and their corresponding history records may eventually need to be written atomically if the application adopts an inventory ledger.

Do not introduce transactions around unrelated operations that do not require them.

### 6.5 Error handling

Distinguish between:

- A record not existing.
- A record existing but being inactive or revoked.
- Invalid input.
- A database constraint violation.
- An unexpected database failure.

A missing record is not necessarily a database failure.

The database layer should report persistence outcomes clearly. The service layer should decide what those outcomes mean for the application operation, and the route layer should translate them into the documented HTTP response.

Never expose raw SQL errors, database internals, or sensitive information in public API responses.

---

## 7. How New Features Should Extend the Database

When implementing a feature, use this sequence:

1. **Define the domain concepts.** Identify the entities, valid states, business rules, and operations in `crates/domain/`.
2. **Determine persistence needs.** Decide which information must survive application restarts and which values can be derived.
3. **Review the existing schema.** Reuse existing tables only when they represent the same underlying concept.
4. **Design the smallest appropriate schema.** Add tables, columns, relationships, and constraints only as needed.
5. **Create a migration.** Put the schema change in a new sequential migration under `migrations/`.
6. **Implement database access.** Add focused D1 queries under `crates/backend/src/database/`.
7. **Implement the service operation.** Coordinate database retrieval, domain operations, and persistence in the appropriate backend service.
8. **Define or update the API contract.** Document the endpoint and keep backend and frontend types synchronized in accordance with `docs/api.md`.
9. **Implement frontend functionality.** Use the centralized frontend API client; never access D1 directly.
10. **Test the complete operation.** Test domain rules, persistence, API behavior, invalid input, and relevant failure cases.
11. **Update documentation.** Keep this file, the API documentation, and architectural documentation consistent with the implementation.

Not every feature needs a new table, migration, service, or domain type. Use only the layers and structures that the feature actually requires.

---

## 8. Testing and Development Practices

Database changes should be tested locally before deployment.

At minimum, test:

- Successful insertion and retrieval.
- Updates and deletion or revocation behavior, where applicable.
- Invalid input and database constraints.
- Missing records.
- Duplicate or conflicting records.
- Relationships and foreign-key behavior, when used.
- Atomicity of operations that modify related data.
- Authentication and authorization around private database operations.
- Migration application against a clean local database.

For device authentication specifically, verify that:

- Plaintext device tokens are never stored in D1.
- Revoked devices cannot authenticate.
- Missing and invalid tokens cannot access private data.
- Device-list responses do not expose token hashes.
- Revocation preserves the device record while disabling access.

Do not rely on frontend restrictions or CORS to protect database access. The backend must enforce authorization before performing private application operations.

---

## 9. Deployment and Operational Rules

Local development and production use separate D1 environments.

Before deploying a backend version that depends on a schema change:

1. Verify that the migration works locally.
2. Commit the migration and corresponding backend changes.
3. Apply the migration to the remote D1 database.
4. Verify the remote migration status.
5. Deploy the Worker code that depends on the new schema.
6. Test the relevant API operations against the deployed Worker.

Apply compatible schema changes before deploying code that requires them.

When a schema change requires removing or renaming existing data, use a staged migration strategy so that the currently deployed Worker does not unexpectedly lose compatibility with the database.

Never commit local environment files, enrollment secrets, device tokens, or other credentials.

---

## 10. Keeping This Document Accurate

This document describes both the current database and intended design principles. It is not a declaration that every planned feature table already exists.

Whenever the schema changes:

- Update the current schema section.
- Record new tables and their column purposes.
- Document meaningful constraints, indexes, relationships, and lifecycle rules.
- Update the planned-feature sections when plans become implemented or change.
- Keep migration filenames and API documentation consistent with the implementation.

The migration files are the authoritative history of schema changes. This document explains the resulting schema, its purpose, and the conventions future development should follow.

**Guiding principle:** Keep persistent data meaningful, database access centralized, schema changes explicit, and the design no more complicated than the application's actual requirements.
