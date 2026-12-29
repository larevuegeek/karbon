PORT=3005
# Listening address (default 0.0.0.0). Behind a local reverse proxy, 127.0.0.1 keeps the
# app off the public interface.
# HOST=127.0.0.1
APP_ENV=development
LOG_LEVEL=info
# Also write the logs to a file (appended to, folder created), at its own level if set.
# LOG_FILE=logs/app.log
# LOG_FILE_LEVEL=warn
# Language of Karbon's own messages (masked errors, route/form validation): en (default) or fr.
# APP_LOCALE=fr

{{DB_BLOCK}}

# Auth — required if you use JWT/AuthGuard. Empty disables auth (all tokens rejected).
# `karbon new` wrote a random secret in your .env. The placeholder below is public: the app
# refuses to start with it, in every environment. New secret: `karbon secret --write`.
# Outside development/test, a secret shorter than 32 chars is refused too.
JWT_SECRET=change-me-to-a-random-secret
JWT_EXPIRATION=900
REFRESH_TOKEN_EXPIRATION=2592000
# Prefix of the session cookies (default: karbon). Applications on the same host share the
# browser's cookies whatever their port: give each its own prefix.
# SESSION_COOKIE_PREFIX=myapp

# CSRF protection (double-submit + same-site Origin check). Set to false only for pure APIs.
# Keep it on with browser sessions (the `karbon_auth` cookie of `karbon generate auth`).
CSRF_ENABLED=true

# CORS — empty = deny cross-origin (same-origin only). Set a comma list or "*" to allow.
CORS_ORIGINS=

# Trusted reverse proxies. When Karbon runs behind nginx/Cloudflare (TLS terminated
# upstream), list the proxy IPs so X-Forwarded-For/Proto/Host are trusted for the real
# client IP, rate-limiting and SSR canonical URLs. Empty = Karbon is the edge (headers
# ignored, safe). Use "*" only if you are ALWAYS behind a trusted proxy. CIDR ranges are
# accepted (a CDN in front of the local proxy: list its ranges).
# TRUSTED_PROXIES=127.0.0.1,10.0.0.0/8

# Live debug mode (Symfony `app_dev.php` equivalent). Disabled unless KARBON_DEBUG_KEY is set.
# On a live deployment, append ?__karbon_dev=<KEY> to any URL from an allowed IP to open a
# per-request debug session (verbose errors + debug toolbar + Studio) bound to your IP; the
# rest of the traffic stays in production mode. Deactivate with ?__karbon_dev=off.
# Requires TRUSTED_PROXIES set correctly (real client IP is resolved from X-Forwarded-For).
# KARBON_DEBUG_KEY=change-me-to-a-long-random-secret
# KARBON_DEBUG_IPS=203.0.113.7

# Studio access token in release builds (32+ characters). A release build never logs the
# generated token; set this to choose it, or open Studio from a debug session's toolbar.
# KARBON_STUDIO_TOKEN=

CORS_ORIGINS=http://localhost:3004,http://localhost:3005

UPLOAD_DIR=./uploads
UPLOAD_MAX_SIZE=10485760

SITE_NAME={{PROJECT_NAME_TITLE}}
SITE_URL=http://localhost:3005
BASE_URL=http://localhost:3005/

MAIL_FROM=noreply@localhost
SMTP_HOST=
# 587 (or any port other than 465): STARTTLS, required. 465: implicit TLS (SMTPS).
SMTP_PORT=587
SMTP_USER=
SMTP_PASSWORD=
