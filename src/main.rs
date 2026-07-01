mod framework;
mod pages;

use axum::routing::{get, post};
use axum::{Json, Router};
use axum::http::StatusCode;
use axum::response::Html;
use maud::html;

use framework::handler::handle_page;
use framework::request::PageRequest;
use framework::response::PageResponse;
use framework::Page;
use pages::counter::CounterPage;

async fn index() -> Html<String> {
    let model = CounterPage::init();
    let content = CounterPage::view(&model);
    let model_json = serde_json::to_string(&model).unwrap();

    let page = html! {
        (maud::DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "maudliver counter" }
            }
            body {
                (content)
                script data-model=(model_json) data-endpoint="/api/counter" src="/static/runtime.js" {}
            }
        }
    };

    Html(page.into_string())
}

async fn counter_handler(Json(req): Json<PageRequest>) -> Result<Json<PageResponse>, StatusCode> {
    handle_page::<CounterPage>(req)
}

async fn runtime_js() -> (StatusCode, [(&'static str, &'static str); 1], &'static str) {
    (
        StatusCode::OK,
        [("content-type", "application/javascript")],
        include_str!("../static/runtime.js"),
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/counter", post(counter_handler))
        .route("/static/runtime.js", get(runtime_js));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
