use welds::errors::Result;

use welds::migrations::create_table;
use welds::migrations::types::{OnDelete, Type};
use welds::{
    TransactStart,
    connections::any::AnyClient,
    migrations::{MigrationStep, TableState, up},
};

pub(crate) async fn run_migrations(client: AnyClient) -> Result<()>
where
    AnyClient: TransactStart,
{
    up(&client, &[create_cards, create_deck, create_official_cards]).await?;

    Ok(())
}

fn create_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("cards")
        .id(|c| c("id", Type::Int))
        .column(|c| c("code", Type::String))
        .column(|c| c("quantity", Type::IntSmall))
        .column(|c| c("deck_id", Type::Int).create_foreign_key("decks", "id", OnDelete::Restrict))
        .column(|c| {
            c("official_card_id", Type::Int).create_foreign_key(
                "offical_cards",
                "id",
                OnDelete::Restrict,
            )
        });

    Ok(MigrationStep::new("create_cards_table", m))
}

fn create_deck(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("decks")
        .id(|c| c("id", Type::Int))
        .column(|c| c("name", Type::String));

    Ok(MigrationStep::new("create_decks_table", m))
}

fn create_official_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("official_cards")
        .id(|c| c("id", Type::Int))
        .column(|c| c("set", Type::String))
        .column(|c| c("name", Type::String))
        .column(|c| c("number", Type::String).is_null())
        .column(|c| c("rarity", Type::String).is_null())
        .column(|c| c("released", Type::Date))
        .column(|c| c("picture", Type::String).is_null())
        .column(|c| c("card_type", Type::String));

    Ok(MigrationStep::new("create_official_cards", m))
}
