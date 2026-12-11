
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::http::handlers::users::index,
        crate::http::handlers::auth::register,
        crate::http::handlers::auth::login,
        crate::http::handlers::auth::me
    ),
    components(
        schemas(
            crate::http::handlers::auth::RegisterSchema,
            crate::http::handlers::auth::LoginSchema
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "Users", description = "User API"),
        (name = "Authentication", description = "Authentication API")
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        use utoipa::openapi::security::{
            HttpAuthScheme,
            HttpBuilder,
            SecurityScheme,
        };

        openapi.components
            .get_or_insert_with(Default::default)
            .add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .build()
                )
            );
    }
}
