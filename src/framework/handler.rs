use axum::Json;
use axum::http::StatusCode;
use serde_json::Value;

use super::request::PageRequest;
use super::response::PageResponse;
use super::Page;

pub fn handle_page<P: Page>(req: PageRequest) -> Result<Json<PageResponse>, StatusCode> {
    let model: P::Model = if req.model.is_null() {
        P::init()
    } else {
        serde_json::from_value(req.model).map_err(|_| StatusCode::BAD_REQUEST)?
    };

    let event: P::Event =
        serde_json::from_value(Value::String(req.event)).map_err(|_| StatusCode::BAD_REQUEST)?;

    let new_model = P::update(model, event);
    let html = P::view(&new_model).into_string();
    let model_value = serde_json::to_value(&new_model).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PageResponse {
        target: P::target().to_string(),
        html,
        model: model_value,
    }))
}
