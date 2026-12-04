use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{Json, Query, State},
    http::{HeaderMap, Response, StatusCode, header},
    response,
};
use database_structs::{Card, OfficialCard};
use serde::{Deserialize, Serialize};
use welds::Syntax;

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct CardSearch {
    name: String,
    // number: String,
    // set: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CardSearchResult {
    pub id: i32,
    pub set: String,
    pub name: String,
    pub number: Option<String>,
    pub rarity: Option<String>,
    pub released: String,
    pub picture: Option<String>,
    pub card_type: String,
}

pub async fn card_search(
    State(state): State<Arc<AppState>>,
    Query(payload): Query<CardSearch>,
    // ) -> Result<Response<String>, StatusCode> {
) -> response::Json<Vec<CardSearchResult>> {
    println!("saving card: {payload:#?}");
    // let card_query = OfficialCard::where_col(|c| c.name.equal(&payload.name));
    let card_query =
        OfficialCard::where_col(|c| c.name.ilike(&format!("%{}%", payload.name))).limit(10);
    // .where_col(|c| c.number.equal(&payload.number)) .where_col(|c| c.set.equal(&payload.set));

    let sql = card_query.to_sql(Syntax::Sqlite);
    let cards = card_query.run(&state.database).await.unwrap();
    // println!();
    // println!("Found Cards SQL: {}", sql);
    // println!("Found Cards:\n{:#?}", cards);

    let results: Vec<CardSearchResult> = cards
        .into_iter()
        .map(|card| {
            let card = card.into_inner();
            CardSearchResult {
                id: card.id,
                set: card.set,
                name: card.name,
                number: card.number,
                rarity: card.rarity,
                released: card.released,
                picture: card.picture,
                card_type: card.card_type,
            }
        })
        .collect();

    // Ok(Response::new("ok".into()))
    response::Json(results)
}

pub async fn save_searched_card(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CardSearchResult>,
) -> Result<Response<String>, StatusCode> {
    println!("saving card: {payload:#?}");
    let card_query = OfficialCard::where_col(|c| c.id.equal(payload.id)).limit(1);

    // .where_col(|c| c.number.equal(&payload.number)) .where_col(|c| c.set.equal(&payload.set));

    let sql = card_query.to_sql(Syntax::Sqlite);
    let cards = card_query.run(&state.database).await.unwrap();
    assert!(cards.len() == 1);
    // println!();
    // println!("Foun Cards SQL: {}", sql);
    println!("Saving Card:\n{:?}", cards[0]);
    let card = &cards[0];
    let mut save_card = Card::new();
    // TODO: get the actual codes somwhere or remove this field since it should be in the official_card table
    save_card.code = "PBL".into();
    save_card.deck_id = 1;
    save_card.quantity = 1;
    save_card.official_card_id = card.id;
    // save_card.

    let err = save_card.save(&state.database).await;
    if err.is_err() {
        println!(
            "Failed to save {card:?}: {err:?}",
        );
    }
    Ok(Response::new("ok".into()))
}
