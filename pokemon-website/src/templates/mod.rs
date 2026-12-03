use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

pub(crate) struct HtmlTemplate<T>(pub(crate) T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {err}"),
            )
                .into_response(),
        }
    }
}

#[derive(Debug, Template)]
#[template(path = "index.html")]
pub(crate) struct IndexTemplate {}

pub(crate) async fn index() -> impl IntoResponse {
    let template = IndexTemplate {};
    HtmlTemplate(template)
}


#[derive(Debug, Template)]
#[template(path = "scanner.html")]
pub(crate) struct ScannerTemplate {}

pub(crate) async fn scanner() -> impl IntoResponse {
    let template = ScannerTemplate {};
    HtmlTemplate(template)
}
