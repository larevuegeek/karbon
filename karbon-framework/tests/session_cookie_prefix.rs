//! Two applications on one host share the browser's cookies: a session cookie prefix keeps
//! their sessions apart. The prefix is global to the process, hence a test file of its own
//! with a single test.

use axum::extract::FromRequestParts;
use axum::http::{HeaderMap, Request};
use karbon_framework::config::Config;
use karbon_framework::db::Database;
use karbon_framework::error::AppError;
use karbon_framework::http::AppState;
use karbon_framework::security::{
    AuthGuard, CookiePrefixError, JwtManager, clear_refresh_cookie, default_hierarchy, login_cookie, logout_cookie,
    refresh_cookie, refresh_token_from, set_session_cookie_prefix,
};

const SECRET: &str = "a-test-secret-long-enough-for-hmac-1234";

fn state() -> AppState {
    let config = Config::test_config(SECRET);
    AppState {
        db: Database::connect_lazy(&config).expect("lazy pool"),
        config,
        mailer: None,
        role_hierarchy: default_hierarchy(),
        #[cfg(feature = "templates")]
        templates: karbon_framework::template::TemplateEngine::empty(),
    }
}

async fn user_of(cookies: &str) -> Result<Option<i64>, AppError> {
    let (mut parts, ()) = Request::builder().header("cookie", cookies).body(()).unwrap().into_parts();
    AuthGuard::from_request_parts(&mut parts, &state())
        .await
        .map(|auth| auth.user_id())
}

/// What a browser sends back from a `Set-Cookie` value.
fn pair(set_cookie: &str) -> &str {
    set_cookie.split(';').next().unwrap()
}

#[tokio::test]
async fn a_prefixed_application_leaves_the_sessions_of_the_others_alone() {
    let token = |user| {
        JwtManager::new(SECRET, 60)
            .generate_full("a@example.com", "a@example.com", vec![], Some(user), None, None)
            .unwrap()
    };

    // Nothing chosen: the names every existing application uses.
    let other_access = login_cookie(&token(1), 60, false);
    let other_refresh = refresh_cookie("other", 60, "/auth", false);
    assert!(other_access.starts_with("karbon_auth=") && other_refresh.starts_with("karbon_refresh=other;"));
    assert_eq!(user_of(pair(&other_access)).await.unwrap(), Some(1));

    // A refused prefix changes nothing.
    assert!(matches!(set_session_cookie_prefix("a;b"), Err(CookiePrefixError::Invalid(_))));
    assert!(login_cookie("t", 60, false).starts_with("karbon_auth="));

    set_session_cookie_prefix("shop").unwrap();
    let access = login_cookie(&token(2), 60, false);
    let refresh = refresh_cookie("mine", 60, "/auth", false);
    assert!(access.starts_with("shop_auth=") && refresh.starts_with("shop_refresh=mine;"));
    assert!(logout_cookie(false).starts_with("shop_auth=;"));
    assert!(clear_refresh_cookie("/auth", false).starts_with("shop_refresh=;"));

    // Both sessions in one browser: each application reads its own.
    let jar = [&other_access, &access, &other_refresh, &refresh].map(|c| pair(c)).join("; ");
    assert_eq!(user_of(&jar).await.unwrap(), Some(2));
    let mut headers = HeaderMap::new();
    headers.insert("cookie", jar.parse().unwrap());
    assert_eq!(refresh_token_from(&headers), Some("mine"));

    // The other application's session opens nothing here, even with the same secret.
    assert!(matches!(user_of(pair(&other_access)).await, Err(AppError::Unauthorized(_))));

    assert_eq!(set_session_cookie_prefix("shop"), Ok(()));
    assert_eq!(set_session_cookie_prefix("late"), Err(CookiePrefixError::AlreadySet));
}
