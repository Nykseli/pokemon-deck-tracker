use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{Json, State},
    http::{HeaderMap, Response, StatusCode, header},
};
use database_structs::OfficialCard;
use serde::Deserialize;
use welds::Syntax;

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct SaveCard {
    name: String,
    number: String,
    set: String,
}

pub async fn save_card(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SaveCard>,
) -> Result<Response<String>, StatusCode> {
    println!("saving card: {payload:#?}");
    let card_query = OfficialCard::where_col(|c| c.name.equal(&payload.name))
        .where_col(|c| c.number.equal(&payload.number))
        .where_col(|c| c.set.equal(&payload.set));

    let sql = card_query.to_sql(Syntax::Sqlite);
    let cards = card_query.run(&state.database).await.unwrap();
    println!();
    println!("Foun Cards SQL: {}", sql);
    println!("Foun Cards:\n{:#?}", cards);

    Ok(Response::new("ok".into()))
}

pub async fn card_info(headers: HeaderMap) -> Result<Response<String>, StatusCode> {
    let client = reqwest::Client::new();
    let resp = client
        .get("http://localhost:8080/api/info")
        .headers(headers.clone())
        .send()
        .await
        .unwrap();

    let res_headers = resp.headers();
    let respb = Response::builder();
    let resp = respb
        .header(
            header::CONTENT_TYPE,
            res_headers.get(header::CONTENT_TYPE).unwrap(),
        )
        .status(StatusCode::OK)
        .body(resp.text().await.unwrap())
        .unwrap();

    Ok(resp)
}

pub async fn card_scan(headers: HeaderMap, body: Bytes) -> Result<Response<String>, StatusCode> {
    // TODO: error handling
    let client = reqwest::Client::new();
    let resp = client
        .post("http://localhost:8080/api/scan")
        .headers(headers.clone())
        .body(body)
        .send()
        .await
        .unwrap();

    // TODO: stream x-ndjson response from the server
    let res_headers = resp.headers();
    let respb = Response::builder();
    let resp = respb
        .header(
            header::CONTENT_TYPE,
            res_headers.get(header::CONTENT_TYPE).unwrap(),
        )
        .status(StatusCode::OK)
        .body(resp.text().await.unwrap())
        .unwrap();

    Ok(resp)
}
