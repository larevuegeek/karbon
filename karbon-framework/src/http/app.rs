#[cfg(feature = "studio")]
use axum::Extension;
use axum::{Router, middleware};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tokio::net::TcpListener;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use super::panic::panic_response;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;
use crate::security::RoleHierarchy;

/// Shortest `KARBON_STUDIO_TOKEN` accepted: the generated token is 32 characters too.
#[cfg(feature = "studio")]
const STUDIO_TOKEN_MIN_LEN: usize = 32;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Config,
    pub mailer: Option<Mailer>,
    pub role_hierarchy: RoleHierarchy,
    #[cfg(feature = "templates")]
    pub templates: crate::template::TemplateEngine,
}

/// A modular unit of an application — the building block of the Karbon kernel.
///
/// A `Module` contributes a set of routes (and, in the future, services and
/// startup hooks). It is the extension seam that the upcoming **bundle** system
/// (third-party plugins, see the roadmap) will build on, and it is already
/// useful today to split an application into self-contained pieces:
///
/// ```ignore
/// struct BlogModule;
/// impl karbon::http::Module for BlogModule {
///     fn name(&self) -> &str { "blog" }
///     fn prefix(&self) -> Option<&'static str> { Some("/blog") }
///     fn routes(&self) -> axum::Router<karbon::http::AppState> {
///         axum::Router::new().route("/", axum::routing::get(|| async { "blog" }))
///     }
/// }
///
/// App::new().module(BlogModule).serve().await?;
/// ```
pub trait Module: Send + Sync + 'static {
    /// Human-readable module name (used in startup logs).
    fn name(&self) -> &str;

    /// Routes contributed by this module.
    fn routes(&self) -> Router<AppState>;

    /// Optional mount prefix. `Some("/admin")` nests the routes under it;
    /// `None` (default) merges them at the application root.
    fn prefix(&self) -> Option<&'static str> {
        None
    }
}

/// A **bundle**: a packaged, reusable extension (third-party plugin) that
/// contributes routes and runs startup logic. Richer than a [`Module`]: it has
/// a `boot` lifecycle hook invoked once the [`AppState`] is built.
///
/// Bundles are **compile-time** plugins (a crate implementing this trait added
/// to `Cargo.toml`) — Rust has no stable ABI for dynamic loading. This is the
/// model the whole Rust ecosystem uses.
///
/// ```ignore
/// struct AuthBundle;
/// impl karbon::http::Bundle for AuthBundle {
///     fn name(&self) -> &str { "auth" }
///     fn prefix(&self) -> Option<&'static str> { Some("/auth") }
///     fn routes(&self) -> Router<AppState> { /* … */ Router::new() }
///     fn boot<'a>(&'a self, state: &'a AppState)
///         -> Pin<Box<dyn Future<Output = AppResult<()>> + Send + 'a>>
///     { Box::pin(async move { /* run migrations, seed, warm caches… */ Ok(()) }) }
/// }
///
/// App::new().bundle(AuthBundle).serve().await?;
/// ```
pub trait Bundle: Send + Sync + 'static {
    /// Human-readable bundle name (used in startup logs).
    fn name(&self) -> &str;

    /// Routes contributed by this bundle.
    fn routes(&self) -> Router<AppState> {
        Router::new()
    }

    /// Optional mount prefix (`Some("/admin")` nests; `None` merges at root).
    fn prefix(&self) -> Option<&'static str> {
        None
    }

    /// Startup hook, run once after the [`AppState`] is built (DB connected).
    fn boot<'a>(
        &'a self,
        _state: &'a AppState,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = crate::error::AppResult<()>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }
}

/// Main application builder — the Karbon **kernel**: it assembles the
/// configuration, environment, registered [`Module`]s / [`Bundle`]s and the
/// router, then boots the server.
pub struct App {
    config: Config,
    router: Option<Router<AppState>>,
    modules: Vec<Box<dyn Module>>,
    bundles: Vec<Box<dyn Bundle>>,
    access_control: Option<crate::security::AccessControl>,
    role_hierarchy: Option<RoleHierarchy>,
    error_body: Option<crate::error::ErrorBody>,
    log_file: Option<PathBuf>,
    log_file_level: Option<String>,
    extensions: Vec<RouterExtension>,
    db_init_sql: Vec<String>,
    session_cookie_prefix: Option<String>,
}

/// Puts one value registered with [`App::extension`] on the router.
type RouterExtension = Box<dyn FnOnce(Router<AppState>) -> Router<AppState> + Send>;

impl App {
    /// Create a new App from environment config
    pub fn new() -> Self {
        crate::config::load_env();
        let config = Config::from_env();
        Self {
            config,
            router: None,
            modules: Vec::new(),
            bundles: Vec::new(),
            access_control: None,
            role_hierarchy: None,
            error_body: None,
            log_file: None,
            log_file_level: None,
            extensions: Vec::new(),
            db_init_sql: Vec::new(),
            session_cookie_prefix: None,
        }
    }

    /// Create a new App with a specific config
    pub fn with_config(config: Config) -> Self {
        Self {
            config,
            router: None,
            modules: Vec::new(),
            bundles: Vec::new(),
            access_control: None,
            role_hierarchy: None,
            error_body: None,
            log_file: None,
            log_file_level: None,
            extensions: Vec::new(),
            db_init_sql: Vec::new(),
            session_cookie_prefix: None,
        }
    }

    /// Set the application router
    pub fn router(mut self, router: Router<AppState>) -> Self {
        self.router = Some(router);
        self
    }

    /// Register a [`Module`]. Its routes are mounted (nested under
    /// [`Module::prefix`] if set, otherwise merged at the root). Modules are
    /// applied in registration order, after the base router set via [`App::router`].
    pub fn module<M: Module>(mut self, module: M) -> Self {
        self.modules.push(Box::new(module));
        self
    }

    /// Register a [`Bundle`]. Its routes are mounted and its `boot` hook runs at
    /// startup, after the database connects.
    pub fn bundle<B: Bundle>(mut self, bundle: B) -> Self {
        self.bundles.push(Box::new(bundle));
        self
    }

    /// Install a Symfony-style **firewall** ([`AccessControl`](crate::security::AccessControl)):
    /// declarative URL-pattern → roles rules enforced centrally before handlers run.
    ///
    /// ```ignore
    /// use karbon::security::AccessControl;
    /// App::new().router(base)
    ///     .firewall(AccessControl::new()
    ///         .public("^/login")
    ///         .rule("^/admin", ["ROLE_ADMIN"]))
    ///     .serve().await?;
    /// ```
    pub fn firewall(mut self, access_control: impl Into<crate::security::AccessControl>) -> Self {
        self.access_control = Some(access_control.into());
        self
    }

    /// Set the role hierarchy in code. Takes precedence over `config/security.yaml` and
    /// `config/security.toml`; with none of them,
    /// [`default_hierarchy`](crate::security::default_hierarchy) applies as before.
    ///
    /// ```ignore
    /// App::new()
    ///     .role_hierarchy(RoleHierarchy::from_yaml(include_str!("../config/security.yaml"))?)
    ///     .serve().await?;
    /// ```
    pub fn role_hierarchy(mut self, hierarchy: RoleHierarchy) -> Self {
        self.role_hierarchy = Some(hierarchy);
        self
    }

    /// Choose the JSON body of error responses: [`ErrorBody::Typed`](crate::error::ErrorBody)
    /// by default, [`ErrorBody::Flat`](crate::error::ErrorBody) for `{"error": "<message>",
    /// "status": 404}`.
    pub fn error_body(mut self, body: crate::error::ErrorBody) -> Self {
        self.error_body = Some(body);
        self
    }

    /// Also write the logs to a file, appended to and created with its folder if missing.
    /// Takes precedence over the `LOG_FILE` variable; `LOG_FILE_LEVEL` sets the file's own
    /// level (the console's by default). Without either, logs go to the console only, as
    /// before.
    ///
    /// ```ignore
    /// App::new().log_file(data_dir.join("logs/app.log")).serve().await?;
    /// ```
    pub fn log_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.log_file = Some(path.into());
        self
    }

    /// SQL run on every new database connection, before the pool hands it out.
    ///
    /// For per-connection settings, which a statement run once at startup would give to a
    /// single connection of the pool only:
    ///
    /// ```ignore
    /// App::new()
    ///     .db_init_sql(["PRAGMA synchronous = NORMAL", "PRAGMA cache_size = -64000"])
    ///     .serve()
    ///     .await?;
    /// ```
    ///
    /// Nothing runs by default.
    pub fn db_init_sql<S: Into<String>>(mut self, statements: impl IntoIterator<Item = S>) -> Self {
        self.db_init_sql.extend(statements.into_iter().map(Into::into));
        self
    }

    /// Level of the log file (`"warn"`, `"error"`, or a full `RUST_LOG`-style directive).
    /// Takes precedence over `LOG_FILE_LEVEL`; the console's level by default.
    pub fn log_file_level(mut self, level: impl Into<String>) -> Self {
        self.log_file_level = Some(level.into());
        self
    }

    /// Prefix of the session cookies: with `"shop"`, `shop_auth` and `shop_refresh` instead of
    /// `karbon_auth` and `karbon_refresh`. Takes precedence over `SESSION_COOKIE_PREFIX`.
    ///
    /// A browser shares its cookies between the ports of a host: two applications on
    /// `localhost` or on the same NAS need different prefixes, or signing in to one signs
    /// the other out. Changing the prefix of a deployed application asks its users to sign
    /// in once more. An invalid prefix stops the startup.
    ///
    /// ```ignore
    /// App::new().session_cookie_prefix("shop").router(routes).serve().await?;
    /// ```
    pub fn session_cookie_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.session_cookie_prefix = Some(prefix.into());
        self
    }

    /// Share an application value with every handler — the place for what [`AppState`] does
    /// not carry: a service, a registry, a player… A handler reads it with axum's
    /// `Extension` extractor (re-exported as [`karbon::http::Extension`](crate::http::Extension)).
    ///
    /// The value is cloned for each request: wrap what must be shared, not copied, in an
    /// `Arc`. A value only known once the database is up — created by a [`Bundle`]'s `boot`
    /// — is shared the same way: give the bundle a clone of an `Arc<OnceLock<…>>` and
    /// register another clone here.
    ///
    /// ```ignore
    /// #[derive(Clone)]
    /// struct Player(Arc<AudioPlayer>);
    ///
    /// async fn play(Extension(player): Extension<Player>) -> AppResult<()> { … }
    ///
    /// App::new().extension(Player(Arc::new(AudioPlayer::new()))).router(routes).serve().await?;
    /// ```
    pub fn extension<T>(mut self, value: T) -> Self
    where
        T: Clone + Send + Sync + 'static,
    {
        self.extensions
            .push(Box::new(move |router| router.layer(axum::Extension(value))));
        self
    }

    /// Initialize tracing/logging
    fn init_tracing(&self) {
        let log_file = self.log_file.clone().or_else(crate::logger::log_file_from_env);
        crate::logger::init_tracing(&self.config.log_level, log_file.as_deref(), self.log_file_level.as_deref());
    }

    /// Build CORS layer from config
    fn cors_layer(&self) -> CorsLayer {
        let cors = CorsLayer::new().allow_methods(Any).allow_headers(Any);

        if self.config.cors_origins.contains(&"*".to_string()) {
            cors.allow_origin(Any)
        } else if self.config.cors_origins.is_empty() {
            tracing::warn!("CORS_ORIGINS is empty — no cross-origin requests will be allowed");
            cors
        } else {
            let origins: Vec<_> = self.config.cors_origins.iter().filter_map(|o| o.parse().ok()).collect();
            cors.allow_origin(origins)
        }
    }

    /// Start the server with graceful shutdown support
    pub async fn serve(mut self) -> anyhow::Result<()> {
        self.init_tracing();

        // Refuse to start on an invalid security file rather than run with other roles.
        let (role_hierarchy, hierarchy_source) = crate::security::resolve_app_hierarchy(self.role_hierarchy.take())
            .map_err(|e| {
                anyhow::anyhow!(
                    "Role hierarchy ({} / {}): {e}",
                    crate::security::SECURITY_FILE,
                    crate::security::SECURITY_TOML_FILE
                )
            })?;

        tracing::info!("Role hierarchy: {hierarchy_source}");

        if let Some(body) = self.error_body {
            crate::error::set_error_body(body);
        }
        crate::security::activate_hierarchy(role_hierarchy.clone());

        if let Some(prefix) = cookie_prefix_from(
            self.session_cookie_prefix.take(),
            std::env::var(crate::security::SESSION_COOKIE_PREFIX_ENV).ok(),
        ) {
            crate::security::set_session_cookie_prefix(&prefix).map_err(|e| {
                anyhow::anyhow!("Session cookies ({}): {e}", crate::security::SESSION_COOKIE_PREFIX_ENV)
            })?;
        }

        let db = if self.config.has_database() {
            // SQLite has no host or port: its "address" is the file named by DB_NAME.
            #[cfg(feature = "sqlite")]
            tracing::info!("Opening SQLite database {}", self.config.db_name);
            #[cfg(not(feature = "sqlite"))]
            tracing::info!("Connecting to database at {}:{}", self.config.db_host, self.config.db_port);
            let settings = crate::db::PoolSettings::from_env(self.config.db_max_connections);
            let db = Database::connect_with_init(&self.config, &settings, &self.db_init_sql).await?;
            tracing::info!("Database connected");
            db
        } else {
            tracing::info!("No database configured (DB_NAME empty) — running without a database");
            let settings = crate::db::PoolSettings::from_env(self.config.db_max_connections.max(1));
            Database::connect_lazy_with_init(&self.config, &settings, &self.db_init_sql)?
        };

        // Fail closed on a missing/weak JWT secret: in production a weak or placeholder
        // secret lets an attacker forge tokens, so we refuse to start rather than warn.
        if self.config.jwt_secret.is_empty() {
            if self.config.is_production() {
                anyhow::bail!(
                    "JWT_SECRET is not set in production. Set a random secret of at least {} bytes \
                     (e.g. `openssl rand -base64 48`) or auth cannot be secured.",
                    crate::security::MIN_JWT_SECRET_LEN
                );
            }
            tracing::warn!("JWT_SECRET is not set — authentication is disabled (all tokens are rejected)");
        } else if let Some(refusal) = jwt_secret_refusal(&self.config.jwt_secret, &self.config.environment()) {
            anyhow::bail!(refusal);
        } else if crate::security::is_weak_secret(&self.config.jwt_secret) {
            tracing::warn!(
                "JWT_SECRET is shorter than {} bytes — acceptable in dev, but MUST be replaced \
                 with a strong random value before production.",
                crate::security::MIN_JWT_SECRET_LEN
            );
        }

        // Initialize mailer if SMTP is configured
        let mailer = if !self.config.smtp_host.is_empty() && !self.config.smtp_user.is_empty() {
            match Mailer::new(&self.config) {
                Ok(m) => {
                    tracing::info!("Mailer initialized ({})", self.config.smtp_host);
                    Some(m)
                }
                Err(e) => {
                    tracing::warn!("Mailer initialization failed: {} — emails will be disabled", e);
                    None
                }
            }
        } else {
            tracing::info!("Mailer not configured — emails disabled");
            None
        };

        // Template engine (optional feature)
        #[cfg(feature = "templates")]
        let templates = {
            let tpl_dir = std::env::var("TEMPLATE_DIR").unwrap_or_else(|_| "./templates".to_string());
            if std::path::Path::new(&tpl_dir).exists() {
                match crate::template::TemplateEngine::new(&tpl_dir) {
                    Ok(engine) => engine,
                    Err(e) => {
                        tracing::warn!("Template engine init failed: {} — using empty engine", e);
                        crate::template::TemplateEngine::empty()
                    }
                }
            } else {
                tracing::debug!("No template directory at '{}', using empty engine", tpl_dir);
                crate::template::TemplateEngine::empty()
            }
        };

        let state = AppState {
            db,
            config: self.config.clone(),
            mailer,
            role_hierarchy,
            #[cfg(feature = "templates")]
            templates,
        };

        let cors = self.cors_layer();
        let mut router = self.router.unwrap_or_default();

        // Mount registered modules (the kernel's extension seam).
        for module in &self.modules {
            tracing::info!("Registering module: {}", module.name());
            let routes = module.routes();
            router = match module.prefix() {
                Some(prefix) => router.nest(prefix, routes),
                None => router.merge(routes),
            };
        }

        // Mount registered bundles and run their boot hooks.
        for bundle in &self.bundles {
            tracing::info!("Registering bundle: {}", bundle.name());
            let routes = bundle.routes();
            router = match bundle.prefix() {
                Some(prefix) => router.nest(prefix, routes),
                None => router.merge(routes),
            };
            bundle
                .boot(&state)
                .await
                .map_err(|e| anyhow::anyhow!("Bundle '{}' boot failed: {}", bundle.name(), e))?;
        }

        // Application values (`App::extension`), on every route — modules and bundles too.
        for extend in std::mem::take(&mut self.extensions) {
            router = extend(router);
        }

        // Profiler active in debug builds only
        if cfg!(debug_assertions) {
            tracing::info!("Debug profiler enabled");
            router = router.layer(middleware::from_fn(crate::logger::profiler_middleware));
        }

        // Studio (dev dashboard)
        #[cfg(feature = "studio")]
        let studio_enabled =
            cfg!(debug_assertions) || std::env::var("KARBON_STUDIO").is_ok() || self.config.debug_key.is_some();
        #[cfg(feature = "studio")]
        let studio_collector = if studio_enabled {
            let studio_db = if self.config.has_database() { Some(state.db.pool().clone()) } else { None };
            // A token the operator chose, if long enough to be a credential.
            let chosen_token = std::env::var("KARBON_STUDIO_TOKEN")
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty());
            let chosen_token = match chosen_token {
                Some(t) if t.len() < STUDIO_TOKEN_MIN_LEN => {
                    tracing::warn!(
                        "KARBON_STUDIO_TOKEN is shorter than {STUDIO_TOKEN_MIN_LEN} characters: \
                         ignored, a random token is used instead"
                    );
                    None
                }
                other => other,
            };
            let from_env = chosen_token.is_some();
            let (studio_router, collector, token) = match chosen_token {
                Some(t) => crate::studio::build_with_token(studio_db, t),
                None => crate::studio::build(studio_db),
            };
            // Studio router already has its own state, merge at Router<()> level later
            if cfg!(debug_assertions) {
                // Local dev: the log is the developer's own terminal.
                tracing::info!(
                    "\x1b[38;5;141m⚡ Studio\x1b[0m → http://{}:{}/_studio?token={}",
                    "localhost",
                    self.config.port,
                    token
                );
            } else if from_env {
                tracing::info!("\x1b[38;5;141m⚡ Studio\x1b[0m → /_studio (token from KARBON_STUDIO_TOKEN)");
            } else {
                // Release: logs are shipped and read by more people than the operator, and
                // the token opens Studio from any address. Never log it.
                tracing::info!(
                    "\x1b[38;5;141m⚡ Studio\x1b[0m enabled; its token is not logged in release \
                     builds — open it from a debug session's toolbar, or set KARBON_STUDIO_TOKEN"
                );
            }
            Some((studio_router, collector, token))
        } else {
            None
        };

        // Frontend reverse proxy (enabled via KARBON_FRONTEND_URL env var)
        if let Ok(frontend_url) = std::env::var("KARBON_FRONTEND_URL") {
            tracing::info!("Frontend proxy enabled → {}", frontend_url);
            let proxy = super::FrontendProxy::new(&frontend_url).trust_proxies(self.config.trusted_proxies.clone());
            router = router.fallback(
                move |axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<std::net::SocketAddr>,
                      req: axum::extract::Request| { proxy.clone().handle(addr.ip(), req) },
            );
        }

        // Studio debug toolbar — injected into HTML responses (dev only).
        // Layered here so it runs *inner* to compression: it edits the raw HTML
        // before the CompressionLayer (added below) compresses it.
        #[cfg(feature = "studio")]
        if let Some((_, _, token)) = &studio_collector {
            router = router
                .layer(middleware::from_fn(crate::studio::middleware::studio_toolbar_middleware))
                .layer(Extension(crate::studio::StudioToken(token.clone())));
        }

        // Body size limit
        let body_limit = RequestBodyLimitLayer::new(self.config.body_max_size);

        // Rate limiting (0 = disabled)
        let rate_limit_max = self.config.rate_limit_max;
        let rate_limit_window = self.config.rate_limit_window;

        let csrf_enabled = self.config.csrf_enabled;
        // The Origin check needs the same two settings the CORS layer and the rate limiter
        // already use: which origins the deployment declared, and which proxies may be
        // believed when they rewrite `Host` into `X-Forwarded-Host`.
        let csrf_config =
            super::middleware::CsrfConfig::new(self.config.cors_origins.clone(), self.config.trusted_proxies.clone());

        #[allow(unused_mut)]
        let mut router = router
            // Innermost on purpose: the 500 it builds still goes out through request-id,
            // security headers, CORS and tracing.
            .layer(CatchPanicLayer::custom(panic_response))
            .layer(middleware::from_fn(super::middleware::request_id))
            .layer(middleware::from_fn(super::middleware::security_headers))
            .layer(body_limit)
            .layer(CompressionLayer::new())
            .layer(cors)
            .layer(TraceLayer::new_for_http());

        // CSRF protection (double-submit cookie + same-site Origin check). On by default;
        // Bearer-token API requests are exempt automatically.
        if csrf_enabled {
            router = router.layer(middleware::from_fn(move |req: axum::extract::Request, next: middleware::Next| {
                let config = csrf_config.clone();
                async move { super::middleware::csrf_protection_with(config, req, next).await }
            }));
        }

        // Firewall (Symfony-style access_control): URL-pattern → roles, enforced centrally.
        if let Some(ac) = self.access_control.take() {
            let ac = std::sync::Arc::new(ac);
            router = router.layer(middleware::from_fn_with_state(
                state.clone(),
                move |axum::extract::State(st): axum::extract::State<AppState>,
                      req: axum::extract::Request,
                      next: middleware::Next| {
                    let ac = ac.clone();
                    async move { crate::security::firewall::enforce(ac, st, req, next).await }
                },
            ));
        }

        // LOGIN_PATH: a browser that opens a protected page without a session is sent to
        // the login page. Outside the firewall, so its 401s are covered like a handler's.
        if let Some(login_path) = login_path_from(std::env::var("LOGIN_PATH").ok().as_deref())? {
            tracing::info!("Login page: {login_path} (browsers without a session are redirected to it)");
            router = router.layer(middleware::from_fn(move |req: axum::extract::Request, next: middleware::Next| {
                super::middleware::login_redirect(login_path.clone(), req, next)
            }));
        }

        // Apply rate limiting if configured
        if rate_limit_max > 0 {
            tracing::info!("Rate limiting: {} requests per {}s", rate_limit_max, rate_limit_window);
            router = router.layer(
                super::middleware::RateLimitLayer::new(rate_limit_max, Duration::from_secs(rate_limit_window))
                    .trust_proxies(self.config.trusted_proxies.clone()),
            );
        }

        // `mut` is only needed when the studio feature reassigns `router` below.
        #[allow(unused_mut)]
        let mut router = router.with_state(state);

        #[cfg(feature = "studio")]
        if let Some((studio_router, collector, _token)) = studio_collector {
            router = router
                .nest("/_studio", studio_router)
                .layer(middleware::from_fn(crate::studio::middleware::studio_middleware))
                .layer(Extension(collector));
        }

        // Live debug mode ("app_dev"): outermost layer so its per-request scope wraps every
        // inner middleware (toolbar, studio guard) and the error handler. Present in local
        // debug builds and whenever KARBON_DEBUG_KEY is configured; inert otherwise.
        if cfg!(debug_assertions) || self.config.debug_key.is_some() {
            let dev_cfg = crate::http::dev_mode::DevModeConfig {
                key: self.config.debug_key.clone(),
                allowed_ips: self.config.debug_ips.clone(),
                trusted_proxies: self.config.trusted_proxies.clone(),
                signing_key: format!("{}{}", self.config.jwt_secret, self.config.debug_key.clone().unwrap_or_default())
                    .into_bytes(),
                always_on: cfg!(debug_assertions),
            };
            router = router.layer(middleware::from_fn(
                move |axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<SocketAddr>,
                      req: axum::extract::Request,
                      next: middleware::Next| {
                    let dev_cfg = dev_cfg.clone();
                    async move { crate::http::dev_mode::run(peer.ip(), dev_cfg, req, next).await }
                },
            ));
        }

        let addr = SocketAddr::new(bind_ip(std::env::var("HOST").ok().as_deref()), self.config.port);
        tracing::info!("Server starting on http://{}", addr);

        let listener = TcpListener::bind(addr).await?;
        axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        tracing::info!("Server shut down gracefully");
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Listening address from the `HOST` env var: `127.0.0.1` behind a local reverse proxy keeps
/// the app off the public interface. Unset or empty keeps the historical `0.0.0.0`; so does a
/// value that is not an IP address (with a warning), so a stray `HOST` inherited from the
/// shell cannot stop an existing deployment from starting.
/// Why the server must not start with this (non-empty) `JWT_SECRET`, if it must not.
///
/// - A published placeholder is refused in **every** environment: the key is in Karbon's
///   source, and a development `.env` routinely ends up on a reachable machine (staging,
///   `docker run --env-file .env`, a LAN).
/// - A short secret is still private, so development and test only get a warning. Every
///   other environment — production, but also `staging` or any custom name — refuses it:
///   an unknown environment is treated as exposed, not as a developer's laptop.
fn jwt_secret_refusal(secret: &str, env: &crate::config::Environment) -> Option<String> {
    const HOW: &str = "Run `karbon secret --write` to put a random one in your .env \
                       (or set JWT_SECRET to the output of `openssl rand -base64 48`)";

    if crate::security::is_placeholder_secret(secret) {
        return Some(format!(
            "JWT_SECRET is a placeholder published with Karbon: anyone can sign a valid token \
             with it. {HOW}."
        ));
    }
    if crate::security::is_weak_secret(secret) && !(env.is_development() || env.is_test()) {
        return Some(format!(
            "JWT_SECRET is shorter than {} bytes, which is only tolerated when APP_ENV is \
             development or test (here: {}). {HOW}.",
            crate::security::MIN_JWT_SECRET_LEN,
            env.name()
        ));
    }
    None
}

/// The login page named by `LOGIN_PATH`, if any. A value that is not a local path stops
/// the startup: redirecting every unauthenticated browser to a mistyped or foreign address
/// is not something to discover in production.
fn login_path_from(value: Option<&str>) -> anyhow::Result<Option<std::sync::Arc<str>>> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(path) if super::middleware::is_valid_login_path(path) => Ok(Some(std::sync::Arc::from(path))),
        Some(path) => anyhow::bail!("LOGIN_PATH must be a path of this application such as `/login` (got `{path}`)"),
    }
}

/// The session cookie prefix: the one set in code, then a non-empty `SESSION_COOKIE_PREFIX`.
fn cookie_prefix_from(code: Option<String>, env: Option<String>) -> Option<String> {
    code.or_else(|| env.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()))
}

fn bind_ip(host: Option<&str>) -> std::net::IpAddr {
    use std::net::{IpAddr, Ipv4Addr};
    let all = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
    match host.map(str::trim) {
        None | Some("") => all,
        Some(h) if h.eq_ignore_ascii_case("localhost") => IpAddr::V4(Ipv4Addr::LOCALHOST),
        Some(h) => h.trim_matches(['[', ']']).parse().unwrap_or_else(|_| {
            tracing::warn!("HOST={h:?} is not an IP address: listening on 0.0.0.0");
            all
        }),
    }
}

/// Wait for SIGINT (Ctrl+C) or SIGTERM to gracefully shut down
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("Received Ctrl+C, shutting down..."),
        _ = terminate => tracing::info!("Received SIGTERM, shutting down..."),
    }
}

#[cfg(test)]
mod tests {
    use super::{bind_ip, cookie_prefix_from, jwt_secret_refusal};
    use crate::config::Environment;
    use std::net::IpAddr;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn the_cookie_prefix_set_in_code_wins_and_an_empty_variable_is_ignored() {
        let some = |s: &str| Some(s.to_string());
        assert_eq!(cookie_prefix_from(some("shop"), some("other")), some("shop"));
        assert_eq!(cookie_prefix_from(None, some(" other ")), some("other"));
        assert_eq!(cookie_prefix_from(None, some("  ")), None);
        assert_eq!(cookie_prefix_from(None, None), None);
        // Refused at startup rather than silently replaced by the default.
        assert_eq!(cookie_prefix_from(some(""), some("other")), some(""));
    }

    /// The scaffolded `.env` paired the public placeholder with `APP_ENV=development`,
    /// and only `production` refused it.
    #[test]
    fn a_published_placeholder_never_starts_the_server() {
        for env in ["development", "test", "production", "staging", "Production"] {
            let env = Environment::from_name(env);
            for secret in ["change-me-to-a-random-secret", "change-me", "secret"] {
                assert!(jwt_secret_refusal(secret, &env).is_some(), "{secret} accepted in {}", env.name());
            }
        }
    }

    #[test]
    fn a_short_private_secret_is_tolerated_in_development_and_test_only() {
        let short = "short-but-private";
        for env in ["development", "dev", "test", "DEV"] {
            assert!(jwt_secret_refusal(short, &Environment::from_name(env)).is_none());
        }
        for env in ["production", "prod", "staging", "preprod", "Production"] {
            assert!(jwt_secret_refusal(short, &Environment::from_name(env)).is_some(), "{env}");
        }
    }

    #[test]
    fn a_strong_secret_starts_everywhere() {
        let strong = "0123456789abcdef0123456789abcdef0123456789abcdef";
        for env in ["development", "production", "staging"] {
            assert!(jwt_secret_refusal(strong, &Environment::from_name(env)).is_none());
        }
    }

    #[test]
    fn unset_or_empty_host_listens_everywhere() {
        assert_eq!(bind_ip(None), ip("0.0.0.0"));
        assert_eq!(bind_ip(Some("  ")), ip("0.0.0.0"));
    }

    #[test]
    fn ip_hosts_are_honoured() {
        assert_eq!(bind_ip(Some("127.0.0.1")), ip("127.0.0.1"));
        assert_eq!(bind_ip(Some("localhost")), ip("127.0.0.1"));
        assert_eq!(bind_ip(Some("::1")), ip("::1"));
        assert_eq!(bind_ip(Some("[::1]")), ip("::1"));
    }

    #[test]
    fn a_hostname_keeps_the_historical_default() {
        assert_eq!(bind_ip(Some("web-server-01")), ip("0.0.0.0"));
    }

    /// A hostile `?sort=` reaching `SelectBuilder::order_by` panics on purpose. The
    /// connection must get a 500, not be dropped with no response.
    #[tokio::test]
    async fn a_panicking_handler_gets_a_500() {
        use crate::db::{Order, SelectBuilder};
        use axum::{Router, body::Body, http::Request, routing::get};
        use tower::ServiceExt;
        use tower_http::catch_panic::CatchPanicLayer;

        let app = Router::new()
            .route(
                "/",
                get(|| async {
                    let _ = SelectBuilder::table("posts").order_by("id;DROP TABLE posts", Order::Asc);
                    "unreachable"
                }),
            )
            .layer(CatchPanicLayer::custom(super::panic_response));

        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), 500);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["error"], "internal_error");
    }
}
