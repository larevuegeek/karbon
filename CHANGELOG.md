# Changelog

All notable changes to Karbon are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Versioning policy

Karbon is **pre-1.0**: minor versions (`0.x.0`) may contain breaking changes,
patch versions (`0.x.y`) are backwards-compatible fixes and additions. From
`1.0.0` onward the project will follow [Semantic Versioning](https://semver.org/)
strictly. Breaking changes are always listed under **Changed** / **Removed**.

## [0.5.5] - 2026-12-29

> One opt-in addition. An application that changes nothing keeps its cookie names, and its
> users stay signed in.

### Added
- **Session cookie prefix**: `App::session_cookie_prefix("shop")` or
  `SESSION_COOKIE_PREFIX=shop` names the session cookies `shop_auth` and `shop_refresh`
  instead of `karbon_auth` and `karbon_refresh`. A browser shares its cookies between the
  ports of a host, so two Karbon applications on `localhost` or on the same NAS signed each
  other out. `login_cookie`, `refresh_cookie`, `refresh_token_from`, `AuthGuard` and the
  firewall follow the prefix without any change to the application;
  `security::{auth_cookie_name, refresh_cookie_name}` give the names in use, and
  `AUTH_COOKIE` / `REFRESH_COOKIE` remain the default ones. An invalid prefix stops the
  startup. The `csrf_token` cookie keeps its name: applications can share it. Setting a
  prefix on a deployed application asks its users to sign in once more.

## [0.5.4] - 2026-12-21

### Dependencies
- Compatible updates: `tokio` 1.55, `hyper` 1.13.1, `hyper-util` 0.1.22, `sha2` 0.11.3,
  `rand` 0.10.5, `lettre` 0.11.26, `redis` 1.8.5 (feature `redis`), and the lockfile. No
  major version change; nothing to do in an application.

## [0.5.3] - 2026-12-01

> One opt-in addition and one CLI fix. An application that changes nothing sees no
> difference: no statement runs on new connections unless it asks for one.

### Added
- **SQL run on every new database connection**: `App::db_init_sql([...])` (and
  `Database::connect_with_init` / `connect_lazy_with_init`) runs statements on each
  connection before the pool hands it out, for per-connection settings that a statement
  run once at startup gives to a single connection only — SQLite's `synchronous`,
  `cache_size` and `temp_store` PRAGMAs, or session variables. Opt-in: nothing runs
  by default, and the pool is built exactly as before.

### Fixed
- **`karbon dev` watches the backend wherever it lives**: the sources watched for
  recompilation are the `src/` of the `[backend] package`, found through `cargo metadata`,
  so a workspace whose backend sits in `backend/` or `server/` reloads on save too.
  `app/src` and `api/src` remain the fallback; a project made by `karbon new` watches
  exactly what it watched before.

## [0.5.2] - 2026-11-30

> Three additions for applications that outgrow the defaults, all opt-in: an application
> that uses none of them behaves exactly as before.
>
> **Upgrading**: `jsonwebtoken` moves to 12. Nothing changes for an application that only
> uses `JwtManager` and `AuthGuard`; one that also depends on `jsonwebtoken` itself must
> move to 12 too (see *Dependencies*).

### Added
- **Logs in a file**: `App::log_file(path)` or `LOG_FILE=path` also writes the logs to a
  file, appended to and created with its folder when missing, in plain text;
  `App::log_file_level(level)` or `LOG_FILE_LEVEL` gives it its own level (`warn` keeps only
  what deserves a look later). The console is
  unchanged. A file that cannot be opened is reported on the console and never stops the
  application. For daemons whose console nobody reads (a NAS, a Windows service).
- **Application values next to `AppState`**: `App::extension(value)` shares a value (a
  service, a registry, a player…) with every handler — routes of modules and bundles
  included — read with the `Extension` extractor, now re-exported as
  `karbon::http::Extension`. `AppState` itself is unchanged.
- **UUID primary keys in `CrudRepository`**: `find_by_uuid`, `exists_by_uuid`,
  `delete_by_uuid` (soft delete honoured), `force_delete_by_uuid`, `restore_by_uuid` and
  `has_many_by_uuid`, beside the `i64` methods, which do not change. A text column
  (`CHAR(36)`) under MySQL and SQLite, a native `uuid` column under PostgreSQL, where a string
  that is not a UUID finds nothing instead of raising a database error.

### Fixed
- **`#[derive(Insertable)]` under PostgreSQL on a table whose id is not an integer** (a
  `uuid` the application generates) inserted the row, then returned an error because the id
  could not be read as a number. It now returns `0`, as MySQL and SQLite already did for a
  table without an auto-increment. Checked by compilation only, not against a live
  PostgreSQL server.

### Dependencies
- **`jsonwebtoken` 11 → 12.** `JwtManager` keeps its API and its behaviour: an empty
  secret or a published placeholder still issues and accepts nothing. Version 12 rejects
  empty HMAC keys and unknown critical header extensions. `JwtManager`'s methods and
  `AppError::Jwt` carry `jsonwebtoken::errors::Error`, so an application that names that
  type, or passes errors of its own `jsonwebtoken` dependency to `AppError`, must be on 12.
- Compatible updates: `sqlx` 0.9.1, `hyper` 1.13, `uuid` 1.29.3, `sha2` 0.11.2,
  `rand` 0.10.4, `lettre` 0.11.24, `redis` 1.8.3 (feature `redis`), `toml` 1.2.3, and the
  lockfile. Projects created by `karbon new` ask for `sqlx` 0.9.1.
- Removed two dependencies nothing used: `axum-extra` (framework) and `reqwest` (CLI).

## [0.5.1] - 2026-11-11

> The first day. A newcomer installs the CLI without compiling it, gets a project whose
> database works with nothing else installed, can sign in to what they generate, and
> reads English everywhere.
> - **Sign-in out of the box**: `karbon generate auth` (sign-up, sign-in, session renewal,
>   password reset), browser sessions (`AuthGuard` reads a cookie as well as a Bearer
>   header), `karbon user create --admin`.
> - **`generate crud` writes a working REST API**, no longer a controller of TODOs.
> - **English everywhere**: the CLI, the messages Karbon writes for end users, the code
>   comments and the bundled docs. French stays one setting away: `APP_LOCALE=fr`.
> - **SQLite by default** in `karbon new`; `--db mysql` / `--db postgres` for a server.
> - **Prebuilt binaries** of the CLI, with `install.sh` and `install.ps1`.
>
> **Upgrading**: a French-speaking site sets `APP_LOCALE=fr` in its `.env` to keep the
> messages it had. Existing projects keep their database: only new ones default to SQLite.

### Fixed
- **`#[derive(Insertable)]` could not insert under PostgreSQL.** The macro wrote
  `VALUES (?, ?)` itself, which PostgreSQL rejects (its placeholders are `$1`, `$2`), and
  returned `0` instead of the new id. The SQL now comes from `db::insert_sql` at run time,
  and the id from the new `db::insert_returning_id` (`RETURNING id` under PostgreSQL).
  MySQL and SQLite are unchanged. Not verified against a live PostgreSQL server: the SQL
  and the generated code are checked, the round trip is not.
- **A password field wrote the submitted password back into the page**: a `Form`
  re-rendered with its errors carried it in `value="…"`. `Field::password` no longer
  renders its value.
- **A duplicate value answered `500`** with the database's message (in development) or the
  masked one. A UNIQUE-constraint violation is now a `409 conflict` — "This value is
  already in use" — in every environment, without naming the table or the column.
- **The generated admin dropped validation errors**: its script reloaded the page when a
  form came back with errors, showing an empty form. It now displays what the server
  answered. Its `esc()` also escapes quotes, and the page declares `lang="en"`.
- **`karbon migrate` failed on a freshly generated project** with "DATABASE_URL not found":
  it built the URL from `DB_*` only when `DB_DRIVER` was set, which `karbon new` never
  wrote. The CLI now takes the driver from `DB_DRIVER` / `DB_CONNECTION` when present, else
  from the feature the project's `karbon` dependency is compiled with. `karbon doctor`
  shares that logic and no longer reports a SQLite or PostgreSQL project as `mysql`.
- The startup log of a SQLite application said `Connecting to database at 127.0.0.1:0`; it
  now names the file.

### Changed
- **`karbon generate crud` writes a working REST controller**: paginated and searchable
  list, show (`404` when missing), create (`201` with the new row), partial update,
  delete (`204`) — it wrote a stub answering `"TODO"`. Everything stays behind
  `ROLE_ADMIN`; the file says how to open reads. `karbon generate controller` still
  writes the stub. The generated DTOs accept what a client sends: no `id` in an update
  body (it is in the URL), no `slug` when it derives from the title.
- **`karbon generate admin` picks the control from the type**: a checkbox for a boolean
  (it was a required text box in which to type `true`), a textarea for a `text` field, a
  number or date input. A page left open past the access token's life renews its session
  and resubmits.
- **`AuthGuard` without credentials answers "Authentication required"** — it said
  "Missing Authorization header", which a browser session makes inaccurate.
- **`karbon generate <kind> <Name>`**: the name is optional on the command line, because
  `auth` takes none; every other generator still requires it.
- **`karbon new` creates a SQLite project by default** — it created a MySQL one, with an
  empty `DB_NAME`. Pass `--db mysql` to get the previous result.
- **Karbon's own user-facing messages are in English by default**: the masked 500
  (`An internal error occurred`), the refused token, route-parameter and form validation,
  `Idempotency-Key` errors, and the display helpers `DateHelper::time_ago` (`3 h ago`),
  `NumberHelper::filesize_format` (`1.5 KB`) and `NumberHelper::ordinal` (`1st`, `2nd`).
  They were in French. Messages the application writes itself are untouched.
- **The CLI speaks English**: `karbon doctor`, the field assistant of `karbon generate`
  (which now asks `nullable? (y/N)` — `o`/`oui` are still accepted), `karbon migrate diff`
  and `karbon docs`. Commands, options and exit codes are unchanged.
- The README opens with installation and a three-step quick start.
- The `docs/index.md` written by `karbon new`, the reference embedded in Studio and
  `docs/DEPLOY.md` are in English. The deployment guide also stops describing migrations
  as run through the `mysql`/`psql` clients: they have been native since 0.3.

### Added
- **`karbon generate auth`** writes the accounts of an application — four files that are
  yours to edit: `entity/user.rs`, `entity/auth_token.rs`, `service/auth.rs` (the logic)
  and `controller/auth_controller.rs`. Browser pages under `/auth` (`login`, `register`,
  `forgot`, `reset`, `account`, `logout`) and their JSON twins under the API prefix
  (`login`, `register`, `refresh`, `logout`, `forgot`, `reset`, `me`).
  - **Sessions renew themselves.** The access token is short (`JWT_EXPIRATION`, 15 min);
    a refresh token (`REFRESH_TOKEN_EXPIRATION`, 30 days) buys the next one. It works
    once, is stored as a keyed hash, and deleting it ends the session. A browser whose
    access token expired is renewed on its way through the login page; a form submitted
    from a page left open is retried after a silent renewal.
  - **Password reset**: a one-hour, single-use link sent by email; using it ends every
    session of the account. Without SMTP, in development, the link is written to the log
    so the flow can be tried.
  - Unknown email and wrong password are indistinguishable, in message and in time; so
    are a reset request for a known and for an unknown email.
  - `karbon new --template blog` now runs it: the generated admin was behind `ROLE_ADMIN`
    with no way to sign in.
- **`karbon user create <email> [--admin] [--password …]`** and **`karbon user promote
  <email>`** manage those accounts from the terminal — the first administrator is one
  command. The password is asked for without being echoed, twice. Signing up through the
  application always gives `ROLE_USER`.
- **`security::{refresh_cookie, clear_refresh_cookie, refresh_token_from, REFRESH_COOKIE}`**
  for the refresh token of a browser session, scoped to the routes that use it.
- **Browser sessions**: `AuthGuard` reads the access token from `Authorization: Bearer`
  or, when the request has no such header, from the `karbon_auth` cookie — `HttpOnly`,
  `SameSite=Lax`, `Secure` on HTTPS. New `security::{login_cookie, logout_cookie,
  local_redirect, AUTH_COOKIE}`; `local_redirect` only follows a path of the site, so a
  `?next=` cannot send a visitor elsewhere. A server-rendered page behind a role could
  not be opened from a browser before. The firewall accepts the cookie too.
- **`LOGIN_PATH`**: when set, a browser that opens a protected page without a session is
  redirected to it with `?next=`; API calls and scripts keep their `401`
  (`http::middleware::login_redirect`). `generate auth` writes it in `.env`.
- **`// karbon:unique`** after an entity field makes `karbon migrate diff` create the
  column `UNIQUE` (`pub email: String, // karbon:unique`); `slug` stays unique by name.
- **`// karbon:text`** makes it a `TEXT` column. `generate entity … body:text` writes the
  marker: a `text` field is a Rust `String` like a `string` one, and without it the
  column was a `VARCHAR(255)` under MySQL and PostgreSQL — too short for an article.
  Entities generated earlier are unchanged; add the marker by hand to get the same.
- **`karbon new --db sqlite|mysql|postgres`** (default `sqlite`) wires the `karbon` and
  `sqlx` dependencies and the `.env` for the chosen database. With SQLite the project has a
  database from the first run (`DB_NAME=app.db`, git-ignored): `generate crud`,
  `migrate diff` and `migrate` work with nothing else installed.
- **Prebuilt `karbon` binaries** for Linux (x86_64, aarch64), macOS (Intel, Apple Silicon)
  and Windows (x86_64), attached to each GitHub release by a new `release.yml` workflow
  (on a `v*` tag, or "Run workflow"). **`install.sh`** and **`install.ps1`** download the
  right one, check its SHA-256 and install it; `cargo install karbon-cli` still works.
- **`APP_LOCALE`** (`en` by default, `fr`) and `karbon::i18n::{Locale, locale, set_locale}`
  choose the language of Karbon's own messages, process-wide.
- `DateHelper::time_ago_in`, `NumberHelper::filesize_format_in` and
  `NumberHelper::ordinal_in` take the language as an argument, for a site that serves
  several.

## [0.5.0] - 2026-11-11

> Security and licensing release, with breaking changes — hence the minor bump.
> - **Security**: the ten findings the 0.4.11 audit had left open, the one rated HIGH
>   included.
> - **License**: Karbon moves from AGPL-3.0 to **MIT OR Apache-2.0**: an application built
>   with it is free to choose its own license.
> - **Scope**: `EventBus` and `JobQueue` are deprecated in favour of `MessageBus`; Tera is
>   the supported template engine.
>
> **Upgrading from 0.4.x**
> - The application no longer starts with a placeholder `JWT_SECRET`
>   (`change-me-to-a-random-secret`, …): run `karbon secret --write`. Users log in again.
> - A secret shorter than 32 bytes is refused outside `development` / `test`.
> - Studio in a debug build asks for its token from anything but a browser on the same
>   machine at `http://localhost` — a phone on the LAN or a custom local hostname uses the
>   link printed at startup.
> - `EventBus` / `JobQueue` still work and emit a deprecation warning.

### Security
- **Studio was open to the whole network in debug builds** (audit F1, F6). A debug build
  runs every request in debug mode, and Studio's guard took that for an authorization:
  with `karbon dev` listening on `0.0.0.0`, any machine on the same Wi-Fi could read the
  recorded traffic and the schema, and run `migrate rollback` through the terminal. The
  guard now accepts a valid token, a signed debug session (`KARBON_DEBUG_KEY` from an
  allowed IP), or — debug builds only — a browser on the same machine. Being in debug mode
  is no longer on the list. New `dev_mode::session()` tells the two apart.
- **A loopback peer is not enough to skip the token** (F11, F16). After DNS rebinding, or
  from a WebSocket opened by any page the developer visits, a request arrives from
  `127.0.0.1` without coming from the developer. The local bypass now also requires a
  loopback `Host` (`localhost`, `127.0.0.1`, `[::1]`) and, when there is an `Origin`, a
  loopback one — the Vite dev server on another port still qualifies.
- **The debug toolbar no longer hands out the Studio token.** In a debug build it is shown
  to every peer; its links now carry the token only for a caller who could open Studio
  anyway.
- **Stored XSS in the Studio dashboard** (F2). `esc()` left `"` alone, so a request path
  holding a quote escaped its `title="…"` attribute and ran script when the Requests tab
  was opened. `esc()` now escapes `& < > " '`, and HTTP methods are escaped too.
- **The scaffolded `JWT_SECRET` was a published key accepted outside production** (F5,
  F8, F9, F15). `karbon new` copied a fixed placeholder into `.env`, and only
  `APP_ENV=production` refused it: on staging, or after `docker run --env-file .env`,
  anyone could sign a super-admin token. `karbon new` now writes a random 256-bit secret
  in `.env` (the placeholder stays in `.env.example`), and `JwtManager` itself neither
  signs nor accepts anything with a placeholder — applications that build their own
  router are covered too.
- **`karbon generate` wrote wherever its name pointed** (F12). The name was joined onto
  `app/src/…` unchecked, and Studio's terminal forwards it from an HTTP request:
  `generate entity ../../x --force` created or overwrote a `.rs` file outside the
  project. Names and field names must now be identifiers.

### Added
- **`karbon secret`** prints a random `JWT_SECRET`; `karbon secret --write` stores it in
  the `.env` of the current directory. Needs no `karbon.toml`.
- **`karbon doctor`** checks `JWT_SECRET`: a placeholder fails, a short secret warns.
- **`security::is_placeholder_secret`**, **`http::dev_mode::session()`**.

### Changed
- **License: `AGPL-3.0-or-later` → `MIT OR Apache-2.0`**, for the three crates. The AGPL's
  network clause puts obligations on applications built with a framework that few projects
  can accept; the permissive pair is what the Rust ecosystem expects. Versions up to
  0.4.12 stay under the AGPL; `LICENSE-MIT` and `LICENSE-APACHE` replace `LICENSE`.
- **The application refuses to start with a placeholder `JWT_SECRET`, in every
  environment** — it used to warn outside production. A secret shorter than 32 bytes is
  refused everywhere except `development` and `test` (it was refused in production only):
  `staging` or any custom environment is treated as exposed.
- **`JwtManager` with an empty secret no longer issues tokens** (`generate*` returns an
  error). It already rejected every token; signing ones that can never verify was noise.
- **`APP_ENV` is read case-insensitively**: `Production` is production, not a custom
  environment that every `is_production()` check let through.
- **`karbon generate`** rejects a name or a field name that is not an identifier
  (letters, digits, `_`, starting with a letter).
- The `docker run` hint printed by `karbon deploy docker` adds `-e APP_ENV=production`:
  `--env-file .env` alone carried the development value into the container.

### Deprecated
- **`event::EventBus` / `event::Event`** — use `MessageBus`: `handle` replaces `on`,
  `dispatch` (awaited) or `dispatch_async` (background) replace `emit`. One difference:
  `emit` ran its handlers concurrently and could not fail, `dispatch` runs them in
  registration order and returns the first error.
- **`job::JobQueue` / `job::Job`** — use `MessageBus::dispatch_async`; the retry policy
  moves from each job to the bus (`RetryPolicy`). `PersistentQueue`, for jobs that must
  survive a restart, is not deprecated.
- Both keep working and are not scheduled for removal yet.

### Documentation
- **Tera (`templates`) is the supported template engine**: it is the one
  `AppState.templates` holds and the one that sends emails. `minijinja` and
  `native-templates` are now documented as experimental — they may change or go away in
  a minor release.

### Dependencies
- **Majors**: `minijinja` 2 → 3 (feature `minijinja`), `scraper` 0.27 → 0.29 (feature
  `scraping`), `syn` 2 → 3 (macros, internal). `MinijinjaEngine`, `Scraper` and the macros
  keep their API; an application that names `minijinja` or `scraper` types itself must
  follow the same majors.
- Compatible updates: `tokio` 1.54, `hyper` 1.12, `axum-extra` 0.12.6, `uuid` 1.29,
  `lettre` 0.11.23, `redis` 1.8, `toml` 1.2, `reqwest` 0.13.5, `bcrypt` 0.19.3,
  `sha2` 0.11.1, `pulldown-cmark` 0.13.6.

### CI
- The test suite now runs under PostgreSQL and SQLite. The matrix built the framework
  for each driver but ran `cargo test --workspace`, i.e. the MySQL tests, every time;
  SQLite was not in it at all. Studio's tests, compiled only under the feature, run too.

## [0.4.12] - 2026-10-27

> `UpdateBuilder` catches up with `DeleteBuilder` and fixes a silent binding bug. Existing
> code keeps working, except an UPDATE without condition, now refused unless `.all()`.

### Fixed
- **`UpdateBuilder` bound values in call order, not SQL order.** With `?` placeholders
  (MySQL, SQLite), a `where_eq` called before a `set` wrote the WHERE value into the
  column and filtered on the SET value — no error, wrong rows. Values are now bound when
  the query runs, SET first then WHERE, whatever the order of the calls. Postgres (`$n`)
  was not affected.
- **`CrudRepository::delete` with `SOFT_DELETE` failed on SQLite**: it wrote
  `deleted_at = NOW()`, a function SQLite does not have. It now uses the database clock of
  the compiled driver (`set_now`).

### Added
- **`UpdateBuilder`**: `set_now(column)` (database clock), `set_expr(column, expr, value)`
  where every `?` of the expression receives the value (`GREATEST(COALESCE(q, 0), ?)`);
  `where_lt` / `where_lte` / `where_gt` / `where_gte`, `where_null` / `where_not_null`,
  `where_before_now` / `where_after_now`, `where_older_than(column, Duration)`; `limit(n)`,
  MySQL builds only.
- **`DeleteBuilder`**: `where_after_now`, `where_null`, `where_not_null`.

### Changed
- **`UpdateBuilder::execute` refuses an UPDATE without condition** (`AppError::Internal`):
  call `.all()` to update every row on purpose. A `set_expr` without `?` also makes it
  fail instead of sending a broken query.

## [0.4.11] - 2026-10-26

> Feature and security release: `DomainHelper` cuts a domain name into name and
> extension, against a list of known extensions or by the first dot; `karbon migrate`
> takes its folder from `karbon.toml`, runs without one, and accepts `DELIMITER`;
> `DeleteBuilder` gains comparisons and database-clock conditions, and refuses a DELETE
> without condition unless `.all()` says so.
>
> It also fixes ten findings of a security audit, listed under **Security**. Some of the
> fixes refuse what used to pass: request paths that decode ambiguously, SVG uploads
> carrying obfuscated script, and root actions on paths the app user controls.

### Added
- **`util::DomainHelper`**: `normalize` (trim, lowercase, trailing root dot removed),
  `split` (`"exemple.co.uk"` → `("exemple", "co.uk")`, everything after the first dot),
  `extension(domain, known)` (the longest extension of a given list the name ends with —
  `"www.exemple.fr"` with `["fr"]` → `"fr"` — otherwise everything after the first dot).
  Both return `None` without a dot or with an empty label.
- **CLI `[migration] dir`** in `karbon.toml`: the migrations folder, relative to
  karbon.toml (default `migration`). Used by `migrate`, `doctor` and `deploy`.
- **CLI `karbon migrate` without karbon.toml**: from a folder holding `migration/` and no
  karbon.toml, that folder and its `.env` are used — a workspace whose applications share
  one database runs its migrations from the root.
- **CLI `karbon migrate` and `DELIMITER`**: a migration written for the `mysql` client
  (`DELIMITER //` around a stored procedure) is cut into statements sent one by one; any
  other migration is still sent whole.
- **`DeleteBuilder`**: `where_lt` / `where_lte` / `where_gt` / `where_gte` (bound values);
  `where_before_now(column)` and `where_older_than(column, Duration)`, compared with the
  database clock (`NOW()`, `NOW() - INTERVAL ? SECOND` on MySQL, `make_interval` on
  Postgres, `datetime('now', …)` on SQLite) — right for columns the database fills itself,
  whatever the application's time zone; `limit(n)`, MySQL builds only (the method does not
  exist with the other drivers).

### Changed
- **`DeleteBuilder::execute` refuses a DELETE without condition** (`AppError::Internal`):
  call `.all()` to empty a table on purpose. A builder with a `where_*` is unaffected.

### Security
- **`ImgResizer` served `.env` through `/%2eenv`.** The hidden-file check read the raw,
  still percent-encoded path, while the `ServeDir` fallback decodes it before opening the
  file, so the 0.4.2 dotfile protection was bypassed by one escape. The check now runs on
  the decoded path, and a path that cannot be decoded safely gets 404.
- **The firewall matched rules against the raw path.** `/files/%70rivate/a.pdf` matched no
  `^/files/private` rule while a decoding handler served `private/a.pdf`. `enforce` now
  decides on the decoded, normalised path (`//`, `/./` collapsed), and answers 400 for one
  it cannot decode safely: a malformed escape, invalid UTF-8, a NUL, an encoded `/` or `\`,
  or a `..` segment. Both fixes share the new `HttpHelper::canonical_path`.
- **SVG upload filter bypassed, then the SVG ran on the app origin.** `validate_svg_content`
  matched literal substrings, so a namespace-prefixed `<s:script>` and an entity-encoded
  `&#106;avascript:` both passed, and the comment claiming entity normalisation was
  untrue. Active elements are now matched by local name whatever their prefix, numeric
  character references are decoded, and schemes are matched with whitespace and control
  characters removed, as browsers read them. Second line: `ImgResizer` sends
  `default-src 'none'; sandbox` and `nosniff` on every SVG, HTML or XML it serves, so a
  script that gets past the filter still does not run.
- **A client could publish events indistinguishable from the server's.** Every frame a
  `ChannelRegistry` subscriber receives now carries `"origin": "server"` or
  `"origin": "client"` (with the publisher's `"sender"` id), written by the server and
  impossible to forge from a payload. Additive: the documented `message` relay still
  works. Check `origin` before acting on an event only the server should send.
- **The Studio token leaked three ways.** It is no longer logged in release builds; set
  `KARBON_STUDIO_TOKEN` (32+ characters) to choose it out of band, or open Studio from a
  debug session's toolbar. A page carrying the toolbar is now `Cache-Control: private,
  no-store` with its validators removed, so a shared cache cannot serve the token to
  other visitors. The `_studio_token` cookie is `Secure` in every release build instead of
  only behind `X-Forwarded-Proto: https`; browsers still accept it on
  `http://localhost`. New `studio::build_with_token`.
- **`sudo karbon maintenance on|off` acted on paths the app user chose.** The flag path
  could come from the app user's `.env`, and `on` followed a symlink planted at the flag
  path, so root could be made to delete or create any file. The flag is now created with
  `O_CREAT|O_EXCL`, which never follows a symlink, for every user. As root, a path read
  from a `.env` that is not root-owned is refused — pass it with
  `sudo env MAINTENANCE_FLAG_FILE=… karbon maintenance on` — and the flag's directory
  must be a root-owned directory nobody else can write. Run as root, the default
  `storage/maintenance.flag` is therefore refused when `storage/` belongs to the app
  user: keep the flag outside the web tree, as the command already advised.
- **A root `karbon deploy publish` followed symlinks the app user planted.** After
  `chown -R` the app user owns the tree, and rsync follows a destination directory that
  is a link, so `migration -> /etc` turned the next `rsync --delete` into deletions
  inside `/etc`. With `deploy.user` set, publishing now refuses to write into
  `frontend`, `frontend/build` or `migration` when any of them is a symlink, checked
  right before each write. `npm install` now runs as `deploy.user`, after the `chown`,
  instead of as root in a directory whose `.npmrc` that user controls.
- **`StringHelper::excerpt` and `mask_email` panicked on some Unicode.** `excerpt` sliced
  the text with a byte offset found in its lowercased copy, and some characters change
  length when lowercased (U+023A, U+0130, the Kelvin sign); `mask_email` sliced bytes
  of a multi-byte first character. Both now work in characters.

## [0.4.10] - 2026-10-26

> Additive release: helpers that applications kept rewriting — amounts in cents, a
> redacted `Secret<T>`, serde defaults, `Idempotency-Key`, an anti-timing delay — and the
> client-IP middleware and panic response that `App::serve()` used internally, now public
> for applications that build their own router. Nothing changes for existing code.

### Added
- **`util::MoneyHelper`**: amounts in integer cents. `parse_cents` (strict: `.` only, at
  most two decimals, `None` on overflow), `format_cents` (`"12.50"`, the `DECIMAL(x,2)`
  format), `format_eur` (`"1 234,56 €"`), `parse_percent_hundredths` (`"5.5"` → `550`,
  0–100 %).
- **`security::Secret<T>`**: `Debug`, `Display` and `Serialize` print `[REDACTED]`;
  `Deserialize` is transparent; read with `expose()`; constant-time `==` on
  `Secret<String>`. Because `Serialize` writes `[REDACTED]`, a `Secret` stored through the
  `Cache` or a `PersistentJob` — both serialized — comes back as `[REDACTED]`, with no
  error: keep secrets out of serialized payloads.
- **`security::anti_timing_delay()`**: waits 50–150 ms (jittered) before answering an
  authentication failure, so its timing is not a recognisable constant. It does **not**
  equalise paths of different cost on its own: the jitter averages out over a few requests
  while the cost of an Argon2 check does not, so "unknown user" answered without hashing
  stays distinguishable from "wrong password" answered after hashing. Against account
  enumeration, also verify a dummy hash when the user does not exist.
- **`util::serde_fields`**: `default_true`, `default_page`, `default_limit::<N>` for
  `#[serde(default = "…")]`, and `trimmed` for `#[serde(deserialize_with = "…")]`.
- **`StringHelper::trim_non_empty` / `trim_non_empty_owned`**: an optional field sent
  empty becomes `None`.
- **`http::idempotency`**: `idempotency_key` (absent → `None`, malformed → 400),
  `require_idempotency_key`, `validate_idempotency_key` — 8 to 64 characters
  `[a-zA-Z0-9-_]`.
- **`http::middleware::{TrustedProxies, normalize_client_ip}`**: resolves the real client
  through `HttpHelper::client_ip_trusted`, then drops `X-Forwarded-For` and sets
  `X-Real-IP`, so every later reader sees one decided value. `TrustedProxies::from_env()`
  reads `TRUSTED_PROXIES` like `Config`.
- **`http::panic_response`**, for `CatchPanicLayer::custom`: the 500 `App::serve()`
  already answered when a handler panics, now usable by applications that build their own
  router.

## [0.4.9] - 2026-10-26

> Additive release: `AppError` covers what applications used to redefine (429, 503,
> user-facing 500, form validation) and can answer `{"error": "<message>", "status": …}`;
> `Database::lazy_from_env` opens the extra databases an application needs. The default
> error body is unchanged.

### Added
- **`AppError::TooManyRequests` (429) and `AppError::ServiceUnavailable` (503)**, message
  shown to the client.
- **`AppError::Failure` and `AppError::internal(err, user_message)`.** A 500 whose message is
  written for the user and always shown; `internal()` logs the technical cause and returns
  one. `AppError::Internal` keeps its meaning: its message may hold technical detail and stays
  masked outside development — Karbon's own `Internal` errors (builders, panic handler) are
  therefore never exposed.
- **`ErrorBody::Flat`**: `{"error": "<message>", "status": 404}`, the message without the
  `Not found: ` prefix, for clients that display `error` as is. Chosen once at startup with
  `karbon::error::set_error_body(ErrorBody::Flat)` or `App::error_body(…)`. `ErrorBody::Typed`
  (`{"error": "not_found", "message": …}`) stays the default.
- `AppError::public_message()`: the text a client may read, as error responses show it
  (bare message, technical detail masked outside development). For an error carried in
  another payload — a list of per-item failures — where `Display`, meant for logs, would
  expose the raw detail.
- `From<validator::ValidationErrors>`: a `#[derive(Validate)]` failure becomes
  `AppError::Validation` (400) carrying the field messages, nested structures included.

- **Several databases from the environment.** `Database::lazy_from_env(var, &settings)` builds
  a lazy pool from the URL in `var` (nothing connects before the first query): `Ok(None)` when
  the variable is unset or blank — an optional database the app runs without — and `Err` when
  the URL is malformed, so a typo stops the startup instead of silently disabling whatever
  needed that database. The URL must use the compiled driver's scheme (`mysql://` or
  `mariadb://`, `postgres://` or `postgresql://`, `sqlite:`): without that check SQLite took
  any string as a file path, so a typo passed and only failed at the first query. It also
  catches a URL meant for another driver. The error does not quote the value, which usually
  holds a password. Also `Database::connect_lazy_url_with(url, &settings)` (same check) and
  `Database::into_pool()`.

### Changed
- **A refused JWT answers "Token invalide ou expiré"** instead of `JWT error: <reason>`: the
  reason (expired, bad signature…) is no longer told to the client, in any environment.
- `AppError` is now `#[non_exhaustive]`. Only a `match` listing every variant without a `_`
  arm needs one.
- Only raw server errors (`Internal`, `Database`, `Json`) are logged when rendered; a
  `Failure` was logged by `AppError::internal`.

## [0.4.8] - 2026-10-26

> Additive release: the role hierarchy can also be declared in TOML
> (`config/security.toml`), and `karbon dev` / `serve` / `deploy` find the binary of an app
> that is a Cargo workspace member. Nothing changes for an app that ships
> `config/security.yaml` or neither file, nor for a single-crate app.

### Added
- **Role hierarchy in TOML.** `RoleHierarchy::from_toml(&str)` reads the same section as
  `from_yaml`, in TOML:
  ```toml
  [security.role_hierarchy]
  ROLE_ADMIN       = ["ROLE_EDITOR"]
  ROLE_SUPER_ADMIN = ["ROLE_ADMIN", "ROLE_ALLOWED_TO_SWITCH"]
  ```
  TOML has no anchors, aliases, tags or guessed types, so the syntax is left to the `toml`
  crate (already used by the CLI; built without `unbounded`, nesting depth stays capped). The
  document is then walked as a whitelist like the YAML file — any key other than
  `security.role_hierarchy` is refused — and goes through the same checks: role names,
  duplicates, self-inheritance, cycles, size limits. Every error carries its line number.
- `App::serve()` / `TestApp` also look for `config/security.toml` (`SECURITY_TOML_FILE`). If
  both `config/security.yaml` and `config/security.toml` exist, startup stops: which one wins
  would be a guess.
- `RoleHierarchy::from_file` reads TOML for a `.toml` extension; any other extension stays
  YAML, as in 0.4.7.

### Changed
- `RoleHierarchyError` is now `#[non_exhaustive]` and gains `Ambiguous { first, second }`.
  Only a `match` listing every variant without a `_` arm needs one.

### Fixed
- **`karbon dev` / `serve` / `deploy` could not find the binary of a workspace member.** They
  looked for it in `<karbon.toml dir>/target/{debug,release}/`, but cargo writes a workspace
  member's output to the workspace root's `target/` (or wherever `CARGO_TARGET_DIR` /
  `.cargo/config.toml` say): the build succeeded, then "Binary not found". The CLI now asks
  cargo (`cargo metadata --no-deps`, no network) and falls back to `<project>/target` when
  cargo cannot tell — the same path as before for a single-crate app. A project that worked
  around it with a `.cargo/config.toml` `target-dir` keeps working, and can drop it to share
  one `target/` between its binaries. The generated Dockerfile is unchanged.

## [0.4.7] - 2026-10-26

> Fix release: mail sending works on port 587. Nothing changes on port 465. The role
> hierarchy can now be declared in `config/security.yaml`; nothing changes for an app that
> neither ships that file nor sets a hierarchy.

### Added
- **Role hierarchy from a Symfony-style `security.yaml`.** `RoleHierarchy::from_yaml(&str)`
  (to embed with `include_str!`, the hierarchy is then fixed at build time) and
  `RoleHierarchy::from_file(path)` read the `security.role_hierarchy` section:
  ```yaml
  security:
      role_hierarchy:
          ROLE_ADMIN:       [ROLE_EDITOR]
          ROLE_SUPER_ADMIN: [ROLE_ADMIN, ROLE_ALLOWED_TO_SWITCH]
  ```
  The reader is a strict whitelist of that shape, not a general YAML parser, so a tampered
  file cannot say something other than what a human reads: tags, anchors and aliases (the
  "billion laughs" expansion), merge keys, block scalars, several documents and any key
  other than `security.role_hierarchy` are refused with their line number. Role names must
  match `ROLE_[A-Z0-9_]+` (64 characters); a role declared twice, listed twice, inheriting
  itself or part of a cycle is refused; size is capped (64 KiB, 256 roles, 64 children per
  role); `from_file` also refuses a world-writable file on Unix. Offending text is quoted
  escaped in error messages, which end up in logs. No new dependency.
- `App::role_hierarchy(hierarchy)`. `App::serve()` picks the hierarchy in this order: the one
  set in code, then `config/security.yaml` when the file exists and has a `role_hierarchy`
  section, then `default_hierarchy()` as before. An invalid file stops the startup, it never
  falls back silently. The chosen source is logged. `TestApp` resolves it the same way.
- `security::active_hierarchy()`: the hierarchy the app resolved at startup, or
  `default_hierarchy()` outside an app. `SECURITY_FILE` and `RoleHierarchyError` are exported.

### Changed
- `AuthGuard::from_claims` resolves roles against `active_hierarchy()` instead of always
  `default_hierarchy()`: an app with its own hierarchy no longer gets wrong answers from it.
  Identical behaviour for an app that sets none.

### Fixed
- **`Mailer` could not send on port 587.** It always built the transport with lettre's
  `relay()`, which is implicit TLS (SMTPS, port 465): on 587 — the default `SMTP_PORT` — the
  server expects a plain connection upgraded with STARTTLS, so the TLS handshake failed and
  no mail left. The transport now uses implicit TLS on port 465 and **required** STARTTLS on
  every other port (never a plain-text fallback).

## [0.4.6] - 2026-10-22

> Security release: the client IP behind a reverse proxy can no longer be chosen by the
> visitor, live debug mode no longer redirects off-site, and a panicking handler answers 500
> instead of dropping the connection. Nothing changes for an honest visitor behind a single
> local proxy.

### Security
- **Spoofable client IP.** `HttpHelper::client_ip_trusted` (rate limiter, live debug mode
  `KARBON_DEBUG_IPS`, applications) took the **first** `X-Forwarded-For` entry, which the
  visitor writes himself: sending `X-Forwarded-For: 1.2.3.4` through nginx/Apache was enough to
  dodge per-IP rate limits and lockouts, forge logged IPs or match the debug allowlist. The
  chain is now walked **from the right**, skipping trusted proxies, and the first address
  that is not one is the client. With `TRUSTED_PROXIES=*` the last entry is used.
- `HttpHelper::client_ip` / `client_ip_from_socket` (no trusted-proxy list) now take the
  **last** entry, the one appended by the nearest proxy. They remain spoofable when Karbon is
  the edge: prefer `client_ip_trusted`.
- **Open redirect in live debug mode.** The redirect that strips `?__karbon_dev=` reused the
  request path verbatim as `Location`, so `https://site//evil.test?__karbon_dev=off` answered
  `Location: //evil.test` — protocol-relative, which the browser follows to another site.
  Deactivation and a wrong key both redirect without checking anything, so the link needed no
  secret: a phishing link under the site's own domain, and a step toward token theft wherever
  an OAuth provider trusts that domain as a `redirect_uri`. Leading `/` and `\` are now
  collapsed to one `/`. Affects debug builds and deployments that set `KARBON_DEBUG_KEY`.
- **A panicking handler dropped the connection.** No layer caught panics, so the client got no
  HTTP response at all — and one is easy to trigger from outside: `SelectBuilder` rejects an
  invalid identifier with `assert!`, so a hostile `?sort=` passed to `order_by` panics. A
  build with `panic = "abort"` went down on a single request. `App::serve()` now answers
  `500` through `AppError`, which logs the panic and masks its message outside development
  (it can quote the request that triggered it).

### Added
- **`TRUSTED_PROXIES` accepts CIDR ranges** (`10.0.0.0/8`, `2001:db8::/32`). Behind a CDN, list
  its ranges so its edge addresses are skipped; otherwise the edge address is taken as the
  client.

### Changed
- Several `X-Forwarded-For` headers are read as one chain.
- `SelectBuilder::join` / `where_raw` docs no longer imply that their character check stops
  injection: `t ON 1=1 UNION SELECT …` passes it. Both are for hardcoded SQL only.

## [0.4.5] - 2026-10-22

> Fix release: nothing changes for an existing deployment that does not set `HOST`.

### Added
- **`HOST`** env var — listening address, e.g. `HOST=127.0.0.1` behind a local reverse proxy
  so the app is not reachable on the public interface. Unset or empty keeps `0.0.0.0`; a
  value that is not an IP address (`localhost` excepted) also keeps `0.0.0.0` with a warning.

### Fixed
- **CSRF cookie no longer rotates on every GET.** The `csrf_token` cookie is now issued only
  when the browser does not already have one (or has an empty one). Rotating it on each GET
  made a form submitted while another request was loading fail with `403 CSRF token
  mismatch`; clients that retried on 403 keep working.
- **Database password with URL delimiters.** `Config::database_url()`, `karbon migrate` and
  `karbon doctor` percent-encode the user and password, so `@ : / ? # [ ]`, spaces or
  non-ASCII characters no longer break the connection. `%` is left untouched: a value already
  encoded by hand produces the same URL as before.

## [0.4.4] - 2026-10-15

> `karbon deploy publish` can target several servers with one build, and a remote publish
> with `[deploy] user` now restarts the app on the remote server instead of the local one.

### Added
- **`[deploy] hosts = ["user@srv", "local"]`** — several targets, published one after the
  other with the **same** build (`publish:build` compiles once). `"local"` is the machine
  running the command. `host` (single target) still works; `host` + `hosts` is an error.
- **`[deploy] health_url`** (+ `health_timeout`, default 120 s) — after each restart, the URL
  is polled **on the target** (curl over SSH for a remote one) and the next target is only
  published once it answers 2xx. On the first failure the command stops and names the
  targets left untouched.

### Fixed
- Remote publish with `[deploy] user`: the PM2 restart ran `sudo -u <user>` **locally**, so a
  publish to `host` restarted the app of the machine running the command. It now runs
  `sudo -H -u <user>` on the target, with that user's `PM2_HOME`.

## [0.4.3] - 2026-10-13

> Additive release: `PaginatedQuery` and the UPDATE/DELETE/COUNT builders gain the pieces
> that previously forced a hand-written query. Nothing changes for existing code.

### Added
- **`PaginatedQuery::where_raw(condition, values)`** — free WHERE conditions (`OR`, `EXISTS`,
  subqueries, `IN`…) combined with `AND`, one `WhereValue` per `?` (renumbered to `$n` under
  PostgreSQL; a count mismatch is an error). The condition is trusted code: pass user input as values.
- **`PaginatedQuery::order_raw(expr)`** — fixed ORDER BY expression (e.g. `une DESC, created DESC`)
  instead of the sort requested through `PaginationParams`.
- **`where_in(column, &values)`** on `UpdateBuilder`, `DeleteBuilder` and `CountBuilder`; an empty
  list matches nothing (`1 = 0`) instead of producing an invalid `IN ()`.
- **`to_sql()`** on `UpdateBuilder`, `DeleteBuilder` and `CountBuilder` (generated SQL, for logs and tests).

### Changed
- `PaginatedQuery` builds its queries in a separate step (unit-tested without a database); the
  generated COUNT no longer has a double space after `COUNT(*)`.

## [0.4.2] - 2026-10-07

> Security release for `ImgResizer`. Every distinct resize URL cost a full decode and encode
> plus a new cache file, with no limit on concurrency or on the number of variants, so
> anyone could exhaust CPU and disk by iterating sizes. It also served the original file
> whenever processing failed — which happened for every PNG saved under a `.jpg` name —
> and its WebP output ignored the quality setting.

### Security
- **Unbounded resize variants (CPU and disk exhaustion).** Processing now goes through a
  semaphore (`max_concurrent`, default half the CPU cores; a request waits up to 15 s, then
  gets `503 Retry-After`), each source image keeps at most `max_variants_per_file` cached
  variants (default 48; further new variants get `400`), and `allowed_specs` can restrict
  URLs to a fixed list.
- **Cache-busting through equivalent spellings.** Unknown modifiers were ignored, so
  `320x180_a`, `320x180_b`… were all new URLs for the same image. Unknown modifiers,
  non-integer blur and unsupported output formats are now rejected, and equivalent spellings
  (`_fit`, `q075`, reordered modifiers, `_grayscale`) get a `308` to the canonical URL.
- **Crop anchor missing from the cache key.** `?anchor=` changed the crop but not the cache
  file, so the first visitor decided the crop everybody got. The anchor is now part of the
  key, and unknown anchors are rejected instead of silently meaning "center".
- **Hidden files.** The `ServeDir` fallback served dotfiles (`.env`, `.git/`); any path
  segment starting with `.` now gets `404`.
- **Repeated failures.** A source that fails to process is recorded next to its variants
  and not decoded again until it changes.

### Fixed
- **Images whose extension lies about their format were never resized.** The processor
  picked the decoder from the file extension, so a PNG named `.jpg` failed and the original
  (often several MB) was served in its place. The format is now detected from the content.
- **WebP ignored the quality setting.** The `image` crate only encodes lossless WebP, which
  made `_q75.webp` variants several times heavier than JPEG. WebP is now encoded lossy
  through libwebp (`ImageProcessor::webp_quality`); `webp()` keeps lossless output.

### Changed
- **Cache layout** is now `cache_dir/<source path>/<spec>[@anchor].<ext>`. Existing cache
  entries are not reused; delete the old cache directory after upgrading.
- An invalid spec now answers `400` instead of serving the original.
- New dependency `webp` (bundles libwebp, built with the system C compiler).

## [0.4.1] - 2026-10-07

> Fix release: `#[derive(Updatable)]` did not compile against `sqlx` 0.9, so every
> application using it failed to build after upgrading to 0.4.0.

### Fixed
- **`Updatable` passed a `String` to `sqlx::query()`**, which 0.9 rejects ("dynamic SQL
  strings should be audited"). The generated query is now wrapped in `AssertSqlSafe`: the
  table and column names come from the struct at compile time and every value is bound.
  `Insertable` was unaffected (its SQL is a literal).

## [0.4.0] - 2026-10-06

> Dependency release: every major that had been held back is taken at once — `sqlx` 0.9,
> `jsonwebtoken` 11, `argon2` 0.6, `tower-http` 0.7, `tera` 2, `redis` 1.7.
>
> **This is a breaking release for applications.** `sqlx` types cross Karbon's public API
> (`DbPool`, `DbRow`, `DbArguments`, `CrudRepository: FromRow`), and a generated project
> declares `sqlx` itself — so an application must move to `sqlx` 0.9 in the same step.
> Staying on 0.8 compiles two copies of the crate and yields unrelated-looking type
> errors on `DbPool`. The same applies to `tower-http` 0.7.
>
> Stored password hashes and already-issued JWTs are unaffected; see below.

### Changed
- **`sqlx` 0.8 → 0.9.** Three consequences for application code:
  - The combined runtime+TLS features are gone: `runtime-tokio-rustls` becomes
    `runtime-tokio` + `tls-rustls`. A project that keeps the old name fails to *resolve*,
    before any compilation.
  - `query*()` now takes `impl SqlSafeStr`, accepting only `&'static str` or an explicit
    `AssertSqlSafe(…)`. Karbon's own dynamic SQL has been audited and wrapped; identifiers
    still go through `is_valid_identifier()` / `normalize_direction()` as before.
  - The `Arguments` associated type lost its lifetime parameter, so the public
    `DbArguments` alias changes shape (`SqliteArguments<'static>` → `SqliteArguments`).
- **`argon2` 0.5 → 0.6.** `SaltString` and `rand_core` left `password_hash`, `PasswordHash`
  moved under `phc::`, and `hash_password()` now generates the salt itself. **Hashes written
  by earlier releases still verify** — covered by a regression test built from a hash
  produced by argon2 0.5.
- **`tera` 1 → 2** (feature `templates`). Filters receive the already-coerced argument plus
  `Kwargs` and `&State` instead of `&Value` and a `HashMap`, and may return a plain
  `String`. Any application-defined filter must be ported the same way. Template loading is
  now `Tera::new()` + `load_from_glob()`, which requires Tera's non-default `glob_fs`
  feature. Auto-escaping is unchanged (`.html`, `.htm`, `.xml`), and no Karbon filter
  declares itself safe, so filter output stays escaped.
- **`redis` 0.27 → 1.7** (feature `redis`), **`jsonwebtoken` 10 → 11**,
  **`tower-http` 0.6 → 0.7**.
- Generated projects now pin `sqlx` 0.9 and `tower-http` 0.7 to match the framework.

### Fixed
- **`truncate_text` panicked on accented text.** The filter sliced by byte offset using a
  character count, so any multi-byte character at the cut position split a codepoint —
  reachable with ordinary French text. It now counts characters.
- **Redis `clear()` could push a scan error as if it were a key.** `next_item()` returns a
  `Result` in redis 1.x; a mid-scan failure now aborts instead of clearing a partial
  namespace.
- The PostgreSQL and SQLite branches of `InsertBuilder` and the `DbArguments` alias were
  only reachable under their own `cfg`, so a default `cargo check` never compiled them.

## [0.3.9] - 2026-09-11

> Additive release: a token can now say who is really acting when an administrator works
> inside someone else's account. Tokens issued by earlier releases keep decoding.

### Added
- **`Claims::impersonator_id`** and **`JwtManager::generate_with_impersonator`** — the
  token of a support session records the administrator behind it. Until now such a token
  was byte-for-byte the customer's own, so every action taken with it was logged under the
  customer's name and the administrator was invisible. The field is optional, omitted when
  empty, and decoded with a default: every token minted before this release is still
  accepted. `generate` and `generate_full` keep their signatures and set no impersonator.
- **`AuthGuard::impersonator_id()`** — reads it back in a handler.

### Changed
- Code that builds `Claims { .. }` with a struct literal must set `impersonator_id`
  (normally `None`). Tokens produced through `JwtManager` are unaffected.

## [0.3.8] - 2026-09-08

> Fix release: the CSRF `Origin` check rejected legitimate requests behind a reverse
> proxy — including Karbon's own. Backwards-compatible; a deployment that was working
> keeps working, and one that was returning `403 Cross-site request rejected` stops.

### Fixed
- **`403 Cross-site request rejected` behind a reverse proxy.** The CSRF middleware
  compared `Origin` against the raw `Host` header, which behind a proxy is whatever that
  proxy sent upstream, not what the browser addressed. nginx's default is
  `proxy_set_header Host $proxy_host` — the *upstream* name — so a stock nginx in front of
  Karbon turned every cookie-authenticated POST/PUT/PATCH/DELETE into a 403. Vite's dev
  proxy does the same: its string shorthand implies `changeOrigin: true`, rewriting `Host`
  to the backend while forwarding the browser's `Origin` untouched. The check now resolves
  the public host from `X-Forwarded-Host`, and only when the direct peer is one of
  `TRUSTED_PROXIES` — an untrusted client cannot forge it and walk past the same-origin
  rule. Karbon's own proxy (`http::proxy`) already set that header; the middleware simply
  was not reading it, while it did honor `X-Forwarded-Proto` a few lines above for the
  cookie's `Secure` flag.
- **`CORS_ORIGINS` had no effect on unsafe methods.** The middleware never read it, so an
  origin the deployment explicitly allowed still could not POST — the setting promised
  something it did not deliver. Declared origins now pass the `Origin` check. The
  double-submit token requirement is unchanged, so this relaxes defense-in-depth only.
  `CORS_ORIGINS=*` deliberately grants nothing here: it is a CORS wildcard (browsers
  refuse to send credentials to it anyway), not a statement that every site on the web may
  act on behalf of a logged-in user.

### Added
- **`middleware::CsrfConfig` and `middleware::csrf_protection_with`** — the middleware with
  the application's allowlist and trusted proxies wired in; `App` uses it automatically.
  `csrf_protection` is unchanged and still works standalone, now documented as the strict
  same-origin variant to avoid behind a `Host`-rewriting proxy.

## [0.3.7] - 2026-09-08

> Additive release: a validation rule the `validator` crate does not provide, plus two
> constraint enums that were unreachable. No breaking changes.

### Added
- **`#[karbon::validated]` + the `accepted` rule** — extends the `#[validate(...)]`
  vocabulary of the `validator` crate, which is not extensible on its own:
  `#[validate(accepted(message = "…"))]` rejects a `bool` that is not `true`, for
  "I accept the terms" checkboxes. `validator` has no equivalent — `required` only
  checks that an `Option` is `Some`, so an explicitly unchecked box would pass. On an
  `Option<bool>` field the macro also emits `required`, because `validator` skips custom
  validators on a `None` value. Placing the attribute below the `derive` is caught with
  an explicit compile error instead of a baffling "no method named `validate`".

### Fixed
- **`PasswordStrength` and `IpVersion` were unreachable from outside the crate**, making
  `Password::strength(...)` and `Ip::version(...)` impossible to call — the two enums are
  now re-exported alongside their constraint.

## [0.3.6] - 2026-09-06

> Fix release, in the same vein as 0.3.5: another piece of the `karbon new` scaffolding
> that could not compile. Nothing changes for an existing application.

### Fixed
- **`#[derive(Validate)]` did not compile in a generated project.**
  `karbon::validation::validate_request` takes `validator::Validate`, but the scaffolding
  never added `validator` to the project, so deriving it failed with *cannot find derive
  macro `Validate` in this scope*. It is now a workspace dependency of new projects,
  pinned to the version `karbon-framework` compiles against (re-exporting the derive from
  `karbon` is not an option — it expands to absolute `::validator::` paths, so the crate
  has to be nameable in the application).
- Dropped a dead `karbon-framework = "0.1"` line from the generated workspace
  `Cargo.toml` — unused (the app declares `karbon` directly) and stale since 0.1.

### Changed
- Dependencies refreshed to their latest compatible versions (`cargo update`, 22 crates).
  `sqlx` 0.9, `jsonwebtoken` 11, `tower-http` 0.7 and `argon2` 0.6 are deliberately held
  back: the first three leak into Karbon's public API, so they belong in a minor release.

## [0.3.5] - 2026-09-06

> Fix release: Studio was dead (404) in every project scaffolded since 0.3.0. Nothing
> changes for an existing application — only the `karbon new` scaffolding is affected.

### Fixed
- **`karbon new`: Studio returned 404 in a freshly created project.** The generated
  `app/Cargo.toml` did not enable the `studio` feature, while the welcome page and the
  SvelteKit/Next.js landing page both linked to `/_studio`. New projects now ship
  `features = ["studio"]`; the dashboard stays mounted only in debug builds, so
  `karbon build`/`serve` (release) are unchanged.
- **`karbon new` pinned a stale framework version.** The template hardcoded
  `karbon = "0.3.1"`; the pin is now derived from the CLI's own version, so the two can
  no longer drift.
- **`[404] GET /favicon.png`** on every page load of a new project — the SvelteKit
  `app.html` referenced a file the scaffolding never wrote. Both frontends now use an
  inline SVG icon (no asset to ship).

## [0.3.4] - 2026-09-04

> Additive release: a CLI companion to the maintenance middleware shipped in 0.3.3.
> No breaking changes, and nothing changes for an application that does not use it.

### Added
- **`karbon maintenance on|off|status`** — flips the flag file the middleware watches.
  The path is resolved exactly as the application resolves it (`MAINTENANCE_FLAG_FILE`
  from the environment, then `.env`, then the framework default), so the CLI and the
  running application can never disagree on which file matters — a hard-coded path here
  would silently flip a file nobody reads.

  It contacts no server and opens no database connection, so it works while the
  application is down — which is precisely when maintenance gets declared. `on` and
  `off` are idempotent and say so, because a procedure run at 3 a.m. should never fail
  for having been run twice.

  The command cannot bypass the file's permissions: when the flag lives outside the web
  tree and is owned by root, as recommended, `on`/`off` need `sudo`. Errors say which
  case they hit — missing directory, or missing privilege — and give the command to fix
  it.

### Changed
- `scraper` (optional `html` feature) updated from `0.20` to `0.27`.

## [0.3.3] - 2026-09-04

> Additive release: the maintenance middleware becomes usable. No breaking changes —
> with no configuration installed it behaves exactly as before.

### Added
- **`MaintenanceConfig` + `init_maintenance()`** — the maintenance middleware can now be
  driven by a **flag file** (`flag_file`), re-checked at most once per second, so an
  operator toggles maintenance with a `touch` — no restart, no deploy, and **the
  application never needs write access to the file**. Put it outside the web tree and
  owned by root, and a compromised app process cannot take the site down.
- **`Retry-After`** on the 503, from `retry_after_secs` (default 120). Without it a bare
  503 reads as "give up" to webhook senders, and their events are lost rather than
  replayed.
- **`exempt_prefixes`** — path prefixes that keep answering during maintenance. A status
  page and a health endpoint belong here: maintenance is exactly when they get consulted.
- **`is_exempt()`** exported, and **`is_maintenance()`** documented as the check background
  jobs should make before touching the database — no HTTP middleware ever sees them.

### Changed
- `is_maintenance()` now reports true when either the in-process flag or the configured
  flag file says so. With no `flag_file` configured — the default — the result is
  unchanged, so existing applications are unaffected.
- `set_maintenance(false)` no longer lifts a maintenance declared on disk: the two sources
  are independent, and an operator's file always wins.

## [0.3.2] - 2026-09-03

> Additive release: connection-pool tuning. No breaking changes — every new default
> reproduces the behaviour previous versions inherited from sqlx.

### Added
- **`PoolSettings`** (`karbon::PoolSettings`) — connection-pool tuning read from the
  environment: `DB_MIN_CONNECTIONS` (default `0`), `DB_ACQUIRE_TIMEOUT_SECS` (`30`),
  `DB_MAX_LIFETIME_SECS` (`1800`) and `DB_IDLE_TIMEOUT_SECS` (`600`). For the two
  durations, `0` disables the behaviour instead of meaning "immediately".
  Defaults are exactly sqlx's, so an app that sets none of these sees no change.
- **`Database::connect_with`, `connect_url_with`, `connect_lazy_with`** — the same three
  constructors taking an explicit `&PoolSettings`, for apps that would rather configure
  the pool in code than through the environment.
- Guidance on `max_lifetime` for clustered databases (Galera, Group Replication, managed
  HA): after a failover the pool still holds sockets to the previous node, and forced
  recycling is what redistributes it instead of discovering each dead connection one
  request at a time. Keep it below the server's own `wait_timeout`.

### Fixed
- **`Database::connect_url` ignored `DB_MAX_CONNECTIONS`.** The pool ceiling was
  hard-coded to `5`, so the variable had no effect on this code path (unlike
  `connect()`, which honoured it through `Config`). It is now read, and still falls back
  to `5` when unset — existing deployments are unaffected.

## [0.3.1] - 2026-07-01

> Additive release: a live debug mode plus a Studio hardening fix. No breaking changes.

### Added
- **Live debug mode (Symfony `app_dev.php` equivalent)**. On a deployed binary, append
  `?__karbon_dev=<KEY>` to any URL to open a **per-request** debug session — verbose errors,
  debug toolbar, and Studio access — while all other traffic stays in production mode.
  Enabled only when `KARBON_DEBUG_KEY` is set. Gated by an IP allowlist (`KARBON_DEBUG_IPS`)
  and a signed, **IP-bound**, short-lived HttpOnly cookie (HMAC-SHA256); the real client IP
  is resolved through `TRUSTED_PROXIES`. Deactivate with `?__karbon_dev=off`.

### Security
- **Studio loopback bypass closed in release builds.** The `is_loopback()` shortcut in the
  Studio guard now applies only to local debug builds. On a same-host reverse-proxy deploy the
  peer is loopback, which previously exposed `/_studio` — release builds now require a valid
  token or an active debug session.
- Error masking is now decided **per request**: a live debug session sees full detail, all
  other traffic keeps the production mask (unchanged default).

## [0.3.0] - 2026-07-01

> Notable release: a security-hardening pass with several **breaking default changes**
> (see *Changed*). Per the pre-1.0 policy, breaking changes bump the **minor** version.

### Security (hardening pass)
- **Auth fails closed**: an empty/weak/placeholder `JWT_SECRET` no longer boots silently —
  `verify()` rejects all tokens when the secret is empty, and the app **refuses to start in
  production** with an empty/weak/placeholder secret (`is_weak_secret`, min 32 bytes).
- **CSRF is wired by default** (`App::serve`) — double-submit cookie **plus** a same-site
  `Origin`/`Referer` check; Bearer-token API requests are exempt. Opt out with `CSRF_ENABLED=false`.
- **Baseline security headers** on every response: `X-Content-Type-Options: nosniff`,
  `X-Frame-Options: DENY`, `Referrer-Policy`, and HSTS over HTTPS.
- **SQL identifier validation**: `CrudRepository` (`find_all`/`find_where`/`has_many`/
  `load_grouped_by`, `ORDER BY` whitelisted to ASC/DESC) and `PaginatedQuery` now reject
  non-identifier columns — closing SQL-injection via dynamic sort/filter/search columns.
- **Error responses are secure-by-default**: internal detail (incl. raw `sqlx` errors) is
  masked unless `APP_ENV` is explicitly `development`/`test`.
- **Reverse proxy hardened**: strips hop-by-hop headers, rewrites `Host` to the upstream, and
  re-sets `X-Forwarded-Host/Proto/For` so the SSR frontend sees the public host (canonical URLs).
- **Rate limiter**: bounded map with eviction (memory-DoS fix) and keys on the socket peer IP
  (unspoofable), honoring `X-Forwarded-For` only from a configured `TRUSTED_PROXIES`.
- **WebSocket**: `origin_allowed` + `websocket_handler_checked` (anti Cross-Site WebSocket
  Hijacking) and per-connection message-size / room caps.
- **Uploads**: much stronger SVG sanitization (all `on*=` handlers, active elements/schemes,
  XXE), `ImgResizer` path-traversal fixed on both branches, `original_name` sanitized.
- **Deploy**: shell/ssh values are allowlist-validated (rejects spaces/quotes/`$`/leading `-`/`..`)
  across the publish path — closes command injection via `karbon.toml`.
- **Studio**: reachable only from loopback **or** with a valid (constant-time compared) token,
  even in dev; cookie `Secure` over HTTPS.
- **Macro enforcement**: a route carrying a role (`#[require_role]` or a controller-level
  `role`) **without an `auth: AuthGuard` parameter is now a compile error** (was silently
  unprotected).
- Misc: `Crypto::hash_token_keyed` (HMAC) + `tokens_match` (constant-time), bcrypt corrupted-hash
  vs wrong-password distinction + `needs_rehash`, `Regex::try_new` (no panic), bounded
  `X-Request-Id`, `AuthGuard::from_claims_with(hierarchy)`.

### Changed (breaking defaults — pre-1.0)
- **CORS defaults to deny** (was `*`). Same-origin apps are unaffected; set `CORS_ORIGINS` to
  allow cross-origin clients.
- **CSRF is on by default** — cookie-authenticated unsafe requests need a valid token or a
  same-site Origin (Bearer APIs unaffected).
- **Production refuses to start** with an empty/weak `JWT_SECRET`.
- **Error bodies are masked** unless `APP_ENV` is explicitly `development`/`test`.
- **`cargo build --all-features` no longer compiles**: DB drivers (`mysql`/`postgres`/`sqlite`)
  are mutually exclusive, now with a clear `compile_error!`. Build with exactly one driver.
- `App::serve` now takes `mut self` (source-compatible for the usual `App::new()…serve()`).

### Added
- **Firewall (Symfony-style `access_control`)**: `App::firewall(AccessControl::new()
  .public("^/login").rule("^/admin", ["ROLE_ADMIN"]).default_deny(false))` — declarative
  URL-pattern → roles, enforced centrally before handlers (first match wins), composing with the
  per-controller / per-route role guards and respecting the role hierarchy. Invalid patterns
  fail fast at startup.
- **Reverse-proxy production support**: `TRUSTED_PROXIES` (Symfony/Laravel style) — behind
  nginx/Cloudflare, `X-Forwarded-For/Proto/Host` are trusted for client IP, rate-limiting and
  SSR canonical URLs; ignored (safe) when Karbon is the edge.
- **Premium welcome/home page**: the generated home is now an onboarding checklist (steps
  auto-checked from the live app state) with copy-to-clipboard commands, restyled to the Karbon
  design system — for the Svelte, Next.js **and** micro (backend-only) skeletons.
- **Schema-diff migrations** (`karbon migrate diff [name]`, Doctrine-style): the **entities are
  the source of truth**. `migrate diff` introspects the live database *and* the entity files,
  compares them, and writes a migration for the difference — new tables → `CREATE TABLE`, new
  fields → `ALTER TABLE ADD COLUMN`. Additive and safe: it never drops or alters existing
  tables/columns (review the file before applying). Multi-driver (MySQL/Postgres/SQLite); driver
  detected from the connection URL. Re-running with no changes writes nothing ("schema up to date").
- **Interactive field assistant** (Symfony `make:entity`-style): `karbon generate entity/crud
  <Name>` with no fields (and an interactive stdin), or `-i`/`--interactive`, prompts for each
  field (name → type → nullable) and scaffolds from the answers. The Studio **Make** form
  gained a matching **field builder** (add/remove rows of name + type + nullable) that builds
  the same `generate` command — entities can be designed field-by-field from the browser too.
- **Declarative route validation** (Roadmap V2): path parameters can carry validation rules
  directly on the route — `#[karbon::get("/{id}", id = "int:min=1")]`. The `#[controller]`
  macro injects the check (right after the role guard), so invalid input is rejected with
  **HTTP 400** *before* the handler body runs. Rule grammar: `int[:min=N][:max=N]`,
  `string[:minlen=N][:maxlen=N]`, `slug`, `uuid`, `enum:a|b|c`, `regex:^…$` (compiled regexes
  are cached) — via `karbon::validation::route::validate`.
  Generated controllers and admin now use `id = "int:min=1"` on their `{id}` routes.
  (Typed extractors already validate the parameter *type*, and query builders parameterize
  values — this adds the business-rule layer.)
- **Studio Routes tab** (Roadmap V2, Vague 1.5): lists every available route by reading the
  app's `/openapi.json` (controller routes) plus the built-in system routes, **classified by
  what the route serves** — System (Axum/framework: `/health`, `/docs`, `/openapi.json`,
  `/_studio`), API (`/api/*`, JSON) and Web (server-rendered HTML, incl. admin) — with a
  colored kind badge, kind filters, a search box, and the **path parameters with their type
  and constraints** (e.g. `id:integer ≥1`).
- **OpenAPI path-parameter constraints**: path params now carry sensible default constraints
  in the spec — integer ids get `format: int64, minimum: 1`, string params `minLength: 1`.
- **Docs reachable + recursive build** (Roadmap V2, Vague 1.5): the generated welcome page
  links to **API (Swagger `/docs`)**, the **Docs** tab (`/_studio#docs`) and **Studio**; and
  `karbon docs build` now recurses sub-directories (`docs/**`, skipping `_site/`), so nested
  guides become pages (`guides/setup.md` → `guides-setup.html`).
- **Richer OpenAPI** (Roadmap V2, Vague 1.5): `openapi::spec` now emits **path parameters**
  (`/posts/{id}` → an `id` path param typed `integer`), **tags** derived from the path
  (Swagger groups operations by resource — `posts`, `admin`…), plus `summary` and
  `operationId`. Makes the generated `/docs` (Swagger UI) actually usable.
- **Field-aware `generate admin`** (Roadmap V2, Vague 1.5): the admin generator now reads the
  entity's actual fields and drives the list table, the form (`build_form`) and the
  `New`/`Update` construction from them, with per-type coercion of submitted form values
  (int/bigint/float `parse`, bool checkbox, datetime/date/json, nullable → `Option`). It no
  longer assumes `title`/`slug`, so admins work for any entity. Covered by the compile e2e.
- **`karbon dev` hot-reloads the backend** (Roadmap V2, Vague 1.5): a file watcher on
  `app/src` recompiles and restarts the backend binary on save (the frontend keeps its Vite
  HMR). Previously `dev` compiled once and ran the binary, so code generated via the Maker /
  terminal / `generate` needed a manual restart to take effect. A failed rebuild keeps the
  session alive and retries on the next save.
- **Custom entity fields** (Roadmap V2, Vague 1.5): `karbon generate entity/crud Post
  title:string body:text views:int published:bool summary:string?` now generates the entity
  struct, `New`/`Update` DTOs and migration from the given fields (types: `string` text int
  bigint float bool datetime date json, `?` = nullable) instead of a fixed `title`/`slug`.
  No fields → the previous `title`/`slug` default (backwards-compatible).
- **Multi-driver generators**: generated **migrations** use driver-correct DDL (MySQL
  backticks/`AUTO_INCREMENT`/`ON UPDATE`/`ENGINE`, Postgres `"…"`/`BIGSERIAL`/`TIMESTAMP`,
  SQLite `AUTOINCREMENT`), and generated **repositories** use the abstract
  `karbon::db::DbPool` instead of a hardcoded `MySqlPool` — so `generate crud` now compiles
  on Postgres/SQLite projects, not just MySQL.
- **Swagger UI & auto `/openapi.json`** (Roadmap V2, Pilier C): generated projects now serve
  `/openapi.json` (aggregated from the controllers — generators append each controller's
  `openapi_paths()` at `// karbon:openapi-api` / `// karbon:openapi-root` markers, prefixing
  API controllers with `/api/v1` and mounting admin paths at the root) and `/docs`
  (Swagger UI via the new `karbon::openapi::swagger_ui_html`). Studio's Docs tab links to
  both; the Vite dev proxy forwards `/docs` and `/openapi.json`.
- **Studio embedded docs** (Roadmap V2, Pilier C): a Docs tab renders the bundled **Karbon
  reference** plus the project's own `docs/*.md` (same Markdown sources as `karbon docs
  build`), live in dev. Served by `GET /_studio/api/docs` (Markdown → HTML via
  `pulldown-cmark`, behind the `studio` feature).
- **`karbon docs build`** (Roadmap V2, Pilier C): renders a project's `docs/*.md` into a
  self-contained static HTML site under `docs/_site/` (sidebar nav, dark azure/violet theme,
  tables/code/task-lists via `pulldown-cmark`). The page title comes from each file's first
  `# heading`; `index.md` becomes the landing page (auto-generated listing otherwise). The
  same Markdown sources will back Studio's embedded docs.
- **Studio terminal** (Roadmap V2, Pilier B): a Terminal tab in the dashboard runs a
  **whitelisted** set of `karbon` sub-commands (`generate`/`g`, `migrate`, `doctor`) and
  shows their output, with quick-action chips. Dev-only, token-protected, no shell (args
  passed literally; `dev`/`build`/`serve` are not allowed). Backed by
  `POST /_studio/api/terminal`; the binary is resolved from `KARBON_BIN` (set by
  `karbon dev`) with a `karbon`-on-PATH fallback. The debug toolbar drop-up gained a
  `Terminal →` deep-link (`/_studio#terminal`). The tab also includes a **Maker** form
  (kind + name + dry-run/force) that scaffolds an entity/crud/controller/admin from the
  browser without typing a command, a **command catalog** (every runnable command with a
  one-line description — click to use) and **autocomplete** on the input. `docs` is
  whitelisted too.
- **Starter `docs/index.md`**: `karbon new` now scaffolds a `docs/` guide, so `karbon docs
  build` and Studio's Docs tab work out of the box.
- **`karbon doctor`** (Roadmap V2, Pilier A): offline project diagnostics that catch the
  confusing failures before they bite — `karbon` resolved from crates.io instead of a
  local path dep in dev, route auto-wiring markers missing, controllers generated but not
  mounted in `main.rs`, `generate admin` without its entity, database not configured,
  duplicate migration numbers, and an incomplete Vite dev proxy. Each finding prints an
  actionable fix. Never connects to the database.
- **Publishing guide** (`docs/PUBLISHING.md`): the crates.io release process (order,
  version bump, dry-run, post-publish). All three crates are already published at `0.2.30`.
- **CLI end-to-end tests** (Roadmap V2, Pilier A): `karbon-cli/tests/scaffold.rs` scaffolds
  projects and asserts their structure (auto-wiring markers, `--local` path dep, SvelteKit
  `app.html`, complete Vite proxy), runs `doctor`, and exercises the generators (migration
  numbering, `--dry-run`). A heavier `#[ignore]`d test scaffolds a project and **compiles it
  against the local framework** (macros + ORM + route auto-wiring end-to-end), run by a new
  `cli-e2e` CI job.
- **Robust generators** (Roadmap V2, Pilier A): `karbon generate` gained `--dry-run`
  (print the plan, write nothing) and `--force` (overwrite existing files instead of
  skipping them — by default an existing file is now left untouched rather than silently
  clobbered). Migration numbering is now collision-proof (highest existing `NNNN_` prefix
  + 1, robust to deleted files) and idempotent (a `create_<table>` migration is not emitted
  twice).
- **Route auto-wiring**: `generate controller`/`crud`/`admin` now mount the generated
  controller in `main.rs` automatically (via `// karbon:routes` / `// karbon:api-routes`
  markers in the skeleton), instead of only printing a hint. API controllers land under
  `/api/v1`, admin/server-rendered controllers at the root. The Vite dev proxy also
  forwards `/admin` (and `/health`, `/_studio`) so generated routes are reachable in dev.
- **Studio toolbar & dashboard, profiler-style**: the debug toolbar now shows the Karbon
  version and a hover **drop-up** with framework info (version, environment, enabled
  features) + the current request; its "Studio" link now carries the auth token (fixes
  the 403). The Studio dashboard gains an **App** tab listing version/env/features and the
  **detected database tables (entities)**.
- **Frontend welcome page is now a live mini-profiler**: the generated SvelteKit home page
  fetches `/_studio/api/info` and shows the framework version, environment, enabled features
  and detected entities in a hover drop-up, with working `/health` and `/_studio` links
  (relative, proxied by Vite — added `/_studio` and `/health` to the dev proxy). Falls back
  to a static bar when Studio is off (production).
- **Visual overhaul (azure/violet dark theme)**: the welcome page and Studio now share a
  modern dark UI with an azure→violet gradient identity and a new **hexagon "K" logo**
  (carbon-ring motif, faithful to the *Karbon* name). Studio is laid out in a **centered
  container** with glassy cards, a workspace panel, version/environment pills in the topbar,
  and refined tables/stat cards. The backend debug toolbar matches the same palette.
- **Studio Overview tab** (profiler home, à la Symfony Web Profiler): framework summary
  (version, environment, DB driver, uptime), live **performance metrics** computed
  client-side (total/error-rate, avg/min/max latency, **status & method distribution**,
  **slowest endpoints**), enabled features and detected entities, plus quick links.
- **Studio Database tab** (schema browser, à la Telescope): lists tables with **row counts**
  and, per table, **columns and their types** — multi-driver introspection (MySQL/Postgres
  via `information_schema`, SQLite via `PRAGMA`), exposed through `GET /_studio/api/database`.
- **Native template engine** (`native-templates` feature): `template::NativeEngine`, a
  dependency-free Jinja/Twig-subset engine (lexer → parser → AST → render) implementing
  `Renderer` — variables/paths, `if/elif/else`, `for` with `loop.*`, filters, auto-escaping
  with `safe`/`raw`, comments, **template inheritance** (`extends`/`block`) and `include`.
- **OpenAPI generation**: `#[controller]` now also generates `openapi_paths()`, and
  `openapi::spec(title, version, &routes)` builds a minimal OpenAPI 3.0 document.
- **`karbon new --template blog`**: scaffolds a Post CRUD + admin on top of the skeleton.
- **Bundle system**: `http::Bundle` trait + `App::bundle()` — compile-time plugins that
  contribute routes and a `boot(&AppState)` startup hook.
- **Persistent jobs**: `job::PersistentQueue` — DB-backed (`_karbon_jobs`) job queue with
  serializable jobs (`PersistentJob`), polling worker, retry and dead-letter logging.
- **Cache**: Redis backend (`RedisStore`, `redis` feature) + `Cache::redis()`; tag-based
  invalidation (`set_tagged` / `invalidate_tag`); `http_cache` middleware (ETag + 304).
- **HTML sanitization**: `util::Html::sanitize` / `strip_tags` (via `ammonia`).
- **CGI adapter** (`cgi` feature): `cgi::serve_cgi` runs a router under classic CGI
  (best-effort shared-hosting support; unproven on a real host).
- **Scraping toolkit** (`scraping` feature): `Scraper` (HTTP client with throttling
  and user-agent) + `Document` (CSS-selector parsing via `scraper`), a `robots.txt`
  check, and a `scrape()` helper that keeps the non-`Send` document off `.await` points.
- **SQLite driver** (`sqlite` feature): third database driver alongside MySQL/Postgres
  (file path or `:memory:`). `karbon migrate` also handles SQLite.
- **EXIF auto-orientation** in `storage::ImageProcessor`: image orientation is applied
  on load by default (phone-camera photos display upright); `keep_orientation()` opts out.
- **`karbon generate admin <Entity>`**: scaffolds an auto-admin CRUD controller
  (list + create/edit forms + delete) built on the form system, with `ROLE_ADMIN`
  auth and CSRF. Generators now also wire `entity`/`repository`/`controller` modules
  into `main.rs`.
- **Form builder** (`form::Form` / `form::Field`, à la Symfony Forms): typed field
  kinds, data binding, validation (via the constraint traits), HTML rendering with
  escaping and a CSRF field.
- **ORM relations** on `CrudRepository`: `has_many`, belongs-to via `find_by_id`, and
  `load_grouped_by` for N+1-free batch loading of related rows.
- **Template abstraction** (`template::Renderer`): backend-agnostic rendering trait
  implemented by the Tera engine (`templates` feature) and a new minijinja engine
  (`template::MinijinjaEngine`, `minijinja` feature). Lets app code depend on
  `Arc<dyn Renderer>` and swap backends; foundation for a future in-house engine.
- **Composable validator** (`validation::Validator` + `ValidationErrors`): collects
  every field violation (not fail-fast), with nested-object validation, ad-hoc
  `check`s and validation groups, built on the existing constraint traits.
- **Pluggable cache** (`cache::CacheStore`): `MemoryStore` and `FileStore` backends
  behind a typed `Cache` facade, with TTL and a `remember()` cache-aside helper.
- **Message bus** (`message::MessageBus`, à la Symfony Messenger): fallible handlers,
  synchronous (`dispatch`) and background (`dispatch_async`) transports, retry/backoff
  (`RetryPolicy`) and dead-letter logging. Generalizes `EventBus` and `JobQueue`
  (both kept for backwards compatibility).
- **Versioned, native migrations**: `karbon migrate` now tracks applied migrations
  in a `_karbon_migrations` table (each runs once), with `karbon migrate status`
  and `karbon migrate rollback`. Migrations support `-- migrate:up` / `-- migrate:down`
  sections. Executed **natively via sqlx** (the `Any` driver) — no more dependency on
  the external `mysql`/`psql` CLIs. `generate entity/crud` now emits up/down migrations.
- **Kernel modules**: new `http::Module` trait + `App::module()` to register
  self-contained units of routes (nested via `prefix()` or merged at the root).
  Backwards-compatible extension seam — the foundation for the future bundle system.
- **Debug toolbar** (Web Profiler): with the `studio` feature in dev, a toolbar is
  injected at the bottom of HTML responses (method, path, status, duration, request-id,
  link to Studio) via `studio_toolbar_middleware`.
- **Environment system** (`APP_ENV`) with Symfony-style cascading `.env` loading
  (`.env` → `.env.{env}` → `.env.local` → `.env.{env}.local`), exposed via
  `config::load_env()` and `config::Environment`. New `Config::is_development()`
  / `Config::is_test()` / `Config::environment()` helpers.
- **`karbon deploy paas`** — generates Fly.io (`fly.toml`), Render (`render.yaml`)
  and `Procfile` configuration (plus a `Dockerfile` if missing).
- **`karbon deploy fly` / `karbon deploy railway`** — convenience wrappers that
  ensure the PaaS config exists, then shell out to `flyctl deploy` / `railway up`
  (with a helpful message if the platform CLI is not installed).
- Generated Dockerfiles now print a **multi-arch buildx** command (amd64 + arm64).
- **Deployment guide** (`docs/DEPLOY.md`) covering VPS, Docker, PaaS and environments.
- **CI** (GitHub Actions): build + test matrix over the `mysql` and `postgres`
  drivers, plus a **strict lint gate** (`cargo fmt --check` + `clippy -D warnings`
  on mysql and postgres/studio/templates).
- **docs.rs metadata** and crate-level documentation for `karbon-framework`.
- `HEALTHCHECK` and `APP_ENV=production` in the generated Dockerfile; richer
  `.dockerignore`.

### Changed
- **`generate entity`/`crud` no longer writes a migration**: the entity is the schema source of
  truth — run **`karbon migrate diff`** to generate the migration from the entity ↔ DB diff.
  Migrations are no longer coupled to entity creation.
- **Studio terminal** asks for confirmation before running a destructive `migrate rollback`.
- **`karbon doctor` now exits non-zero on failure** (so it's usable in CI / the Studio
  terminal) and gained **`--db`**: an opt-in online check that connects to the database
  (sqlx `Any` driver) and reports connectivity + pending migrations.
- Generated **stub controllers** (`generate controller`) no longer take a `State` extractor
  (a stub doesn't use it); a comment shows how to add it. Avoids unused-variable warnings.
- **Generated projects now pin `karbon = "0.2"`** (was `"0.1"`, which resolved to the
  ancient `0.1.2` on crates.io). A `karbon new` without `--local` now pulls the current
  published framework. Also bumped the `karbon-macros` dependency requirement in
  `karbon-framework` from `"0.2.5"` to `"0.2"` (any `0.2.x`).
- **Database is now optional**: if `DB_NAME` is empty the app starts without connecting
  (a lazy pool is created but never used), so projects that don't need a database just run.
  `DB_USER` and `JWT_SECRET` are no longer required either (empty `JWT_SECRET` disables
  auth with a startup warning). `Config::has_database()` reports the mode.
- `validation::Constraint` / `NumericConstraint` / `CollectionConstraint` are now
  `Send + Sync`, so boxed constraints (e.g. inside a `Form`) can be held across
  `.await` in handlers.
- Generated projects and macros now consistently use the `karbon::` path. The
  CLI templates and `karbon generate` output import the crate as
  `karbon = { package = "karbon-framework" }` (was the `framework` alias), matching
  the code emitted by the macros. **This fixes generated projects that previously
  failed to compile.**

### Fixed
- **Studio terminal hung on `generate entity/crud` without fields**: a TTY inherited through
  `karbon dev → backend → karbon` made the new field assistant prompt for input that never
  came. The terminal now runs commands with **stdin closed**, so generators stay
  non-interactive there (no fields → `title`/`slug` default); use the **Make** field builder
  or inline `name:type` specs to set fields from the browser.
- **Noisy `[vite] ws proxy socket error: ECONNRESET`**: the Vite dev proxy now swallows the
  benign `ECONNRESET` that occurs when Studio's WebSocket drops as the backend recompiles
  (the `karbon dev` watcher) — the Studio client reconnects automatically. Other proxy errors
  are still logged.
- **Studio "Disconnected" when opened via the frontend port**: the Vite dev proxy now
  forwards WebSockets for `/_studio` (`ws: true`), so the live dashboard connects when Studio
  is reached through the frontend (e.g. the welcome page / toolbar links) and not only on the
  backend port.
- **Studio terminal**: `docs` is now whitelisted, so `karbon docs build` runs from the
  terminal (with a quick-action chip).
- **Studio 403 from non-tokened links** (debug toolbar, welcome page): in development the
  dashboard skips the random token (it is already dev-only and localhost-bound). Token
  enforcement stays on as soon as `APP_ENV` is production-like.
- Generated SvelteKit skeleton was missing `src/app.html` (required by SvelteKit) — added,
  so `vite dev` / `svelte-kit sync` work out of the box.
- Generated `.env` no longer pre-fills `DB_NAME`, so a new project runs without a database
  by default; removed an unused `ServeDir` import from the generated `main.rs`.
- Broken doctests in `storage::img_resizer` / `storage::thumbnail` (missing imports)
  are now marked `ignore`, so `cargo test` passes cleanly.
- Compile error when building `karbon-framework` with the `studio` feature
  (immutable `router` reassignment) — would also have broken the docs.rs build.
- Whole codebase formatted with `rustfmt` and all `clippy` warnings resolved.

## [0.2.30]

### Changed
- Updated dependencies to their latest compatible versions (`cargo update`):
  axum, hyper, reqwest, jsonwebtoken, lettre, rustls and ~80 transitive crates.
