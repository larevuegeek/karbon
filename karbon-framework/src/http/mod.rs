mod app;
pub mod dev_mode;
pub mod idempotency;
pub mod middleware;
mod panic;
pub mod proxy;
mod response;
pub mod ws;

pub use app::{App, AppState, Bundle, Module};
/// axum's extractor for the values registered with [`App::extension`].
pub use axum::Extension;
pub use panic::panic_response;
pub use proxy::FrontendProxy;
pub use response::JsonResponse;
