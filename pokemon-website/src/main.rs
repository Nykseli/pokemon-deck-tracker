mod migrations;
mod scan_api;
mod templates;

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use welds::connections::any::AnyClient;

use crate::{
    migrations::run_migrations,
    scan_api::{card_info, card_scan, save_card},
    templates::{index, scanner},
};

struct AppState {
    database: AnyClient,
}

#[tokio::main]
async fn main() {
    let database = welds::connections::connect("sqlite://meow.db")
        .await
        .unwrap();

    run_migrations(database.clone())
        .await
        .expect("Failed to run migrations");

    let state = Arc::new(AppState { database });
    // build our application with a single route
    let app = Router::new()
        .route("/", get(index))
        .route("/scanner", get(scanner))
        .route("/api/scan", post(card_scan))
        .route("/api/save", post(save_card))
        .route("/api/info", get(card_info))
        .with_state(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
