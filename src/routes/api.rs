use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::auth;
use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", auth::register);
    route.post("/login", auth::login);

    route.get("/users", users::index);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", auth::me);
    });
    route.fallback(async || laravel::abort(404));
}
