mod framework;
mod pages;

use axum::Router;
use axum::http::StatusCode;

use framework::handler::page_routes;
use pages::counter::CounterPage;
use pages::todo::TodoPage;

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
        .merge(page_routes::<CounterPage>())
        .merge(page_routes::<TodoPage>())
        .route("/static/runtime.js", axum::routing::get(runtime_js));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
