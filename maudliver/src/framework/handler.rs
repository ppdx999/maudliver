use axum::Json;
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::get;
use axum::Router;
use maud::html;
use serde_json::Value;

use super::request::PageRequest;
use super::response::{PageResponse, PatchEntry};
use super::Page;

pub fn page_routes<P: Page + 'static>() -> Router {
    Router::new().route(
        P::path(),
        get(render_page::<P>).post(handle_event::<P>),
    )
}

async fn render_page<P: Page>() -> Html<String> {
    let model = P::init();
    let content = P::view(&model);
    let model_json = serde_json::to_string(&model).unwrap();

    let page = html! {
        (maud::DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "maudliver" }
            }
            body {
                (content)
                script data-model=(model_json) src="/static/runtime.js" {}
            }
        }
    };

    Html(page.into_string())
}

async fn handle_event<P: Page>(
    Json(req): Json<PageRequest>,
) -> Result<Json<PageResponse>, StatusCode> {
    let model: P::Model = if req.model.is_null() {
        P::init()
    } else {
        serde_json::from_value(req.model).map_err(|_| StatusCode::BAD_REQUEST)?
    };

    let event: P::Event =
        serde_json::from_value(Value::String(req.event)).map_err(|_| StatusCode::BAD_REQUEST)?;

    let old_markup = P::view(&model);

    match P::update(model, event, req.params) {
        super::Update::Render(new_model) => {
            let new_markup = P::view(&new_model);
            let model_value =
                serde_json::to_value(&new_model).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let patches = super::diff::diff(&old_markup, &new_markup)
                .into_iter()
                .map(|p| PatchEntry {
                    id: p.id,
                    html: p.html,
                })
                .collect();

            Ok(Json(PageResponse {
                patches,
                model: model_value,
                redirect: None,
            }))
        }
        super::Update::Redirect(url) => {
            Ok(Json(PageResponse {
                patches: vec![],
                model: serde_json::Value::Null,
                redirect: Some(url),
            }))
        }
    }
}
