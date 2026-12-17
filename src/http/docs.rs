use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Laravel for Rust API",
        version = "1.0.0",
    ),
)]
pub struct ApiDoc;

pub async fn serve_openapi() -> axum::Json<utoipa::openapi::OpenApi> {
    axum::Json(ApiDoc::openapi())
}

pub async fn serve_scalar_ui() -> axum::response::Html<&'static str> {
    axum::response::Html(
        r#"<!doctype html>
<html>
  <head>
    <title>API Documentation</title>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
  </head>
  <body>
    <script
      id="api-reference"
      data-url="/api/docs/openapi.json">
    </script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
  </body>
</html>"#,
    )
}
