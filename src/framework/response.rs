use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct PageResponse {
    pub html: String,
    pub model: Value,
}
