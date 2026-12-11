# Project Architecture

## 1. Overall Architecture

The project is a modular, cross-platform personal tracking application intended to run as a Progressive Web App (PWA) on Android and iOS.

The application consists of three primary layers:

- **Frontend:** SvelteKit + TypeScript. Responsible for the user interface, navigation, browser APIs, local device storage, and user interaction.
- **Backend:** Rust. Runs as a Cloudflare Worker and provides the HTTP API, device authentication, application services, database access, and external integrations.
- **Domain:** Rust. Contains application concepts, business rules, domain operations, and invariants. Independent of the frontend, HTTP implementation, database, and platform-specific APIs.
- **Database:** Cloudflare D1. Stores persistent application data and is accessed exclusively through the backend.

The frontend communicates with the backend through HTTPS API requests. The backend authenticates requests, coordinates application operations, and accesses the database as necessary.

The frontend is publicly accessible, but the backend and database must not provide unrestricted access to application data.

### Shared Application Data

The application is intended for a small number of explicitly authorized devices.
All enrolled devices access the same application data.

Device authentication identifies and authorizes the requesting device. It does
not identify a separate user dataset.

Feature data must not be partitioned by device ID. Device IDs may be stored as
audit metadata, such as identifying which device recorded an injection.

The backend is authoritative for all shared state.

### Dependency Direction

Dependencies must follow this direction:

1. The domain crate has no dependency on the backend or frontend.
2. The backend depends on the domain crate.
3. The frontend communicates with the backend through its documented API.
4. The frontend must never access the database directly.
5. The domain must never depend on database, HTTP, authentication, or frontend-specific implementations.

Keep these boundaries explicit. A layer should communicate with another layer through its public interfaces rather than accessing its internal implementation.

---

## 2. Project Directory Responsibilities

### Root Directory

- `Cargo.toml`: Defines the Rust workspace and its member crates.
- `README.md`: Provides project overview, setup instructions, development commands, and deployment instructions.
- `.gitignore`: Excludes generated files, local configuration, secrets, and build artifacts.
- `migrations/`: Contains version-controlled database migrations. All database schema changes must be represented here.
- `docs/`: Contains architectural documentation, API specifications, and database documentation.

### `crates/domain/`

Contains the application's domain logic.

Organize domain code by feature or business domain rather than by technical implementation.

Each domain module owns its relevant:
- Domain entities and data types.
- State representations.
- Business rules and invariants.
- Operations and calculations.
- Domain-specific errors, where appropriate.

Examples:
- `inject/`: Injection records, injection state, injection scheduling rules, and related operations.
- `grocery/`: Grocery items, list state, and grocery-related operations.
- `common/`: Genuinely shared domain concepts and errors.

The domain crate must remain independent of infrastructure.

It must not:
- Execute SQL queries.
- Make HTTP requests.
- Authenticate devices.
- Access browser or operating-system APIs.
- Know how or where its data is persisted.

Prefer Rust's type system to represent valid states and prevent invalid operations.

### `crates/backend/`

Contains the server-side implementation and is deployed as a Cloudflare Worker.

The backend is responsible for translating external requests into application operations and coordinating the necessary infrastructure.

Organize backend code by responsibility:

#### `routes/`

Defines HTTP endpoints and handles request/response conversion.

Responsibilities:
- Define API routes and HTTP methods.
- Deserialize and validate request formats.
- Authenticate and authorize protected requests.
- Call the appropriate application service.
- Convert service results and errors into HTTP responses.

Routes should remain relatively thin. Business rules and database implementation do not belong here.

#### `services/`

Acts as the application layer.

Coordinates domain operations with persistence and external services.

Responsibilities:
- Load the necessary domain data.
- Invoke domain operations.
- Coordinate multiple domain operations when necessary.
- Persist resulting changes.
- Trigger external effects, such as notifications, when applicable.
- Return results to the route layer.

Services determine the sequence of operations required to fulfill an application request. They should not independently reimplement domain rules.

For example, recording an injection might involve:
1. Loading the relevant injection history.
2. Constructing the appropriate domain state.
3. Applying the domain operation.
4. Persisting the resulting record.
5. Returning the updated information.

Services must use the domain crate for business rules rather than duplicating those rules.

#### `database/`

Contains all database access and persistence implementation.

Responsibilities:
- Execute D1 queries.
- Convert database records into appropriate application/domain data types.
- Insert, update, delete, and retrieve records.
- Handle database-specific errors.
- Implement transactions or other atomic operations when necessary.

Database queries must not be scattered throughout routes, domain modules, or frontend features.

Database-specific implementation details must remain isolated from the domain.

#### `auth/`

Contains device authentication and authorization implementation.

The application does not require traditional user accounts, usernames, passwords, or third-party identity providers.

Instead, access is restricted to explicitly authorized devices.

Responsibilities:
- Validate device credentials.
- Issue and validate device tokens.
- Support individual device revocation.
- Protect endpoints that access private application data.

Device tokens must be generated securely, stored appropriately, and transmitted only over HTTPS.

Store token hashes rather than reusable plaintext device tokens in the database.

The initial enrollment secret must be kept in Cloudflare Worker secrets and must never be included in frontend code or committed to the repository.

Authentication must be enforced by the backend, independently of frontend restrictions.

CORS is a supplementary browser security mechanism, not an authentication system.

---

### `frontend/`

Contains the SvelteKit + TypeScript PWA.

The frontend is responsible for presentation and user interaction. It must not be responsible for enforcing authoritative business rules or accessing the database.

#### `src/routes/`

Contains SvelteKit file-based routes.

Each route should be a thin entry point that renders its corresponding feature page.

Examples:
- `/inject` renders the injection feature.
- `/grocery` renders the grocery feature.
- `/settings` renders the settings feature.

The root `+layout.svelte` owns the persistent application shell, including shared navigation and layout elements.

Routes should not contain substantial feature-specific business logic or duplicate feature implementations.

#### `src/lib/features/`

Contains the implementation of individual frontend features.

Each feature owns its:
- Pages and feature-specific components.
- Feature-specific TypeScript types.
- API operations.
- Local state.
- Presentation logic and user interaction.

Examples:
- `inject/`: Injection interface, injection-related components, state, and API operations.
- `grocery/`: Grocery list interface and related functionality.
- `settings/`: Application settings and device-related settings.

Features should be independent of one another. A feature must not directly depend on another feature's internal implementation.

If multiple features genuinely require the same functionality, move that functionality into an appropriate shared module.

#### `src/lib/shared/`

Contains functionality used by multiple features.

- `api/`: Centralized HTTP API client, request configuration, authentication headers, and common API error handling.
- `components/`: Reusable UI components.
- `navigation/`: Shared navigation components and navigation-related functionality.

Individual features should use the centralized API client rather than implementing their own HTTP communication infrastructure.

#### `src/lib/state/`

Contains genuinely application-wide client-side state.

Examples include application-wide settings or information required by multiple features.

Keep feature-specific state inside its respective feature directory. Avoid creating a large global state object containing unrelated application data.

---

## 3. Feature Organization and Independence

Organize the application around features and business domains, not individual screens or technical implementation details.

Each feature should have a clear ownership boundary.

For example, the injection feature owns injection-related concepts, operations, UI, and API functionality. The grocery feature owns its corresponding functionality.

A feature may require changes across multiple layers:

- Domain logic belongs in the corresponding domain module.
- Request coordination belongs in a backend service.
- HTTP endpoints belong in backend routes.
- Database queries belong in backend database modules.
- User interaction belongs in the corresponding frontend feature.
- Shared functionality belongs in the appropriate shared module.

Features should not directly access the internal implementation of other features.

Cross-feature functionality should be coordinated through well-defined public interfaces, shared domain concepts, or backend application services.

Do not create a separate Rust crate for every feature. Start with modules inside the domain and backend crates. Split modules into separate crates only when there is a concrete architectural reason.

Do not introduce generic feature registration systems, plugin architectures, or unnecessary abstraction layers merely to accommodate hypothetical future features.

---

## 4. Data, Business Logic, and Persistence

### Domain Logic

Business rules and domain invariants belong in Rust's domain crate.

The frontend may perform basic validation to improve usability, but the backend must never rely on frontend validation for correctness or security.

The backend must invoke the appropriate domain operations before persisting changes.

Avoid maintaining independent implementations of the same business rules in TypeScript and Rust.

### Injection Domain

The injection domain owns:
- Injection side and injection history concepts.
- Validated local date and time types.
- Injection interval validation.
- Side alternation.
- Recommended next-injection calculations.
- Manual reminder override semantics.

Scheduling calculations use local calendar dates rather than elapsed seconds.

An injection recorded before 04:00 local time uses the preceding calendar date
as the scheduling base. An injection at exactly 04:00 uses its actual date.

With no injection history, the recommendation is tomorrow at the configured
reminder time, using the left side.

### Application Operations

Backend services coordinate application operations using the following general sequence:

1. The route authenticates and authorizes the request.
2. The service retrieves the necessary data through the database layer.
3. The service constructs or updates the appropriate domain state.
4. Domain operations enforce business rules and invariants.
5. The service persists the resulting changes.
6. The service triggers any necessary external effects.
7. The route returns an appropriate HTTP response.

Not every operation requires every step.

Operations that modify related data must be performed atomically when necessary to prevent inconsistent state.

### Injection Application Operations

The injection service coordinates:
- Loading shared injection history, settings, and inventory.
- Calling domain scheduling operations.
- Recording injection events.
- Updating inventory.
- Managing the manual reminder override.

Recording an injection must be atomic across history insertion, inventory
decrement, and reminder override reset.

Use D1 batch operations for this multi-statement write. Use a unique request ID
to make retries idempotent.

### Database Design

The database represents persistent application data and domain entities, not individual GUI pages.

- Store meaningful historical records where appropriate rather than only overwriting the latest state.
- Keep database schema changes in version-controlled migrations.
- Use appropriate constraints and relationships to maintain data integrity.
- Keep database queries and persistence logic inside the backend database layer.
- Avoid storing redundant information that can be derived reliably from existing records.

The database schema and domain model should correspond conceptually, but they do not need to be identical. Database-specific representations should be converted into appropriate domain types.

See `docs/database.md` for database-specific conventions and schema documentation.

---

## 5. API and Communication

The frontend communicates with the backend exclusively through its HTTPS API.

The backend is the authoritative interface for accessing and modifying application data.

### Frontend API Client

All frontend API requests should go through the centralized API client in `frontend/src/lib/shared/api/`.

The client is responsible for:
- Configuring the backend base URL.
- Attaching the stored device authentication token.
- Handling common HTTP behavior.
- Converting unsuccessful responses into consistent errors.
- Providing a consistent interface for feature-specific API modules.

Feature-specific API modules should define the operations relevant to their feature while relying on the shared client for actual HTTP communication.

### API Contracts

API request and response formats must be explicit and consistent.

- Document endpoints, HTTP methods, request bodies, responses, and errors in `docs/api.md`.
- Keep frontend TypeScript types synchronized with backend API contracts.
- Prefer generating shared types from a single source of truth when practical.
- Do not expose internal database structures unnecessarily through API responses.
- Never trust client-provided identifiers, timestamps, or other values without appropriate validation.

Changes to API contracts should be reflected in the documentation and corresponding frontend/backend implementations.

---

## 6. Device Authentication and Security

The frontend is publicly accessible, but application data is private.

Possessing the frontend source code or accessing the hosted PWA must not grant access to the database.

### Device Enrollment

Only explicitly authorized devices should receive access.

The initial enrollment process should:
1. Accept an enrollment secret supplied by the user.
2. Validate that secret against a server-side Cloudflare Worker secret.
3. Generate a cryptographically secure, unique device token.
4. Store a hash of that token in the database.
5. Return the plaintext token to the enrolling device for local storage.

The enrollment secret must never be embedded in the frontend.

### Subsequent Requests

After enrollment:
- The frontend stores its device token locally.
- The frontend attaches the token to authenticated API requests.
- The backend validates the token before executing protected operations.
- Invalid, missing, or revoked tokens must not receive access to private application data.

Device tokens should be independently revocable.

Use HTTPS for all communication. Do not treat CORS, frontend visibility restrictions, or obscurity of API endpoints as substitutes for authentication.

Keep all database access behind the Cloudflare Worker. Never expose database credentials or unrestricted database access to the frontend.

---

## 7. Frontend, PWA, and Deployment

The frontend is a PWA intended for installation and use on Android and iOS.

Responsibilities include:
- Providing a responsive interface for both mobile platforms.
- Managing application navigation.
- Using browser APIs where appropriate.
- Managing locally stored device credentials.
- Supporting installation as a PWA.
- Handling connectivity and API errors appropriately.

The frontend and backend are deployed independently.

- The frontend is hosted as a static application, such as through GitHub Pages.
- The backend runs as a Cloudflare Worker.
- Persistent application data is stored in Cloudflare D1.

Configure SvelteKit for static deployment and account for the hosting provider's URL/base-path requirements.

Do not assume that browser capabilities, notifications, background execution, or storage behavior are identical between Android and iOS. Implement platform-dependent behavior in the frontend and isolate it from domain logic.

The backend must remain functional independently of the frontend's hosting provider.

### Injection Feature

The Injection feature is implemented under:
frontend/src/lib/features/inject/

Its route is:
frontend/src/routes/inject/+page.svelte

The persistent application navigation is owned by the root layout and
implemented under:
frontend/src/lib/shared/navigation/

The frontend may format and validate input for usability, but it must not
calculate authoritative injection recommendations.

---

## 8. Development Practices and Architectural Rules

- Prefer small, focused modules over large files with unrelated responsibilities.
- Keep public interfaces explicit and internal implementation details private where practical.
- Prefer Rust's type system to represent valid states and prevent invalid operations.
- Keep domain logic independent of infrastructure.
- Keep database access inside the backend database layer.
- Keep HTTP request/response handling inside backend routes.
- Keep application coordination inside backend services.
- Keep device authentication inside the backend authentication layer.
- Keep frontend feature-specific state and logic inside their respective feature directories.
- Use shared frontend modules only for genuinely reusable functionality.
- Avoid giant global state objects.
- Avoid unnecessary abstractions, generic frameworks, and premature optimization.
- Do not introduce a dependency or architectural layer without a concrete need.
- Keep API request/response contracts explicit and consistent.
- Keep TypeScript and Rust interfaces synchronized.
- Write tests for domain operations, important invariants, authentication, database operations, and API behavior.
- Use database migrations for all schema changes.
- Keep documentation updated when architectural decisions, database schemas, or API contracts change.
- Never commit secrets, device tokens, private credentials, or local environment configuration.

When uncertain where a piece of logic belongs, ask which layer owns the responsibility rather than placing it wherever implementation is most convenient.

---

## 9. Adding a New Feature

When implementing a new feature, follow this general process:

1. **Define the feature:** Identify its purpose, required behavior, domain concepts, and interactions with existing features.
2. **Define domain concepts:** Identify the entities, valid states, business rules, and operations. Add a Rust domain module if new domain logic is required.
3. **Define persistence:** Determine what information must be stored and whether existing database structures are sufficient. Add migrations when necessary.
4. **Implement database access:** Add the required queries and persistence functions to the backend database layer.
5. **Implement application services:** Coordinate data retrieval, domain operations, persistence, and external effects.
6. **Implement API endpoints:** Add routes and explicitly define request/response contracts.
7. **Implement frontend functionality:** Create the feature directory, components, state, and API operations.
8. **Add navigation:** Add a SvelteKit route and navigation entry if the feature should be directly accessible.
9. **Test:** Test domain behavior, persistence, API operations, and frontend interactions. Verify that existing features remain functional.
10. **Document:** Update API, database, and architectural documentation where applicable.

Not every feature requires changes to every layer. Do not create unnecessary domain modules, database tables, or backend services for features that do not need them.

Implement features independently whenever practical. Avoid modifying unrelated features simply to accommodate new functionality.

---

## 10. Recommended Project Development Lifecycle

Develop the application incrementally. Establish the complete communication and persistence path before building out many individual features.

### Phase 1: Project Foundation

- Configure the Rust workspace and crate dependencies.
- Initialize the SvelteKit + TypeScript frontend.
- Configure the Cloudflare Worker and D1 database.
- Establish local development and deployment workflows.
- Verify that the frontend can communicate with the backend.

### Phase 2: Security and Infrastructure

- Implement device enrollment and token generation.
- Implement token validation and revocation.
- Establish the database access layer.
- Configure migrations.
- Verify that unauthorized requests cannot access application data.

### Phase 3: First Complete Feature

Implement one feature, preferably injections, from beginning to end:

- Domain types and operations.
- Database schema and migrations.
- Database access functions.
- Backend application services.
- HTTP API endpoints.
- Frontend API operations.
- Frontend components and pages.

Test the entire process on both Android and iOS.

Use this implementation to validate the architecture before expanding the application.

### Phase 4: Additional Features

Add subsequent features using the established conventions.

Reuse existing shared infrastructure where appropriate, but do not introduce abstractions solely because multiple features might eventually need them.

### Phase 5: Refinement and Expansion

As the application grows:
- Improve error handling and testing.
- Refine frontend state management.
- Add notifications and other external integrations when needed.
- Improve deployment and migration workflows.
- Extract separate crates or architectural layers only when actual complexity justifies them.
- Update documentation as the architecture evolves.

The architecture should support future expansion without requiring every possible feature or abstraction to be designed in advance.

**Guiding Principle:** Keep the domain independent, the backend authoritative, the frontend focused on presentation, and the infrastructure isolated behind clear interfaces. Prefer the simplest implementation that preserves these boundaries.
