use welds::errors::Result;

use welds::migrations::types::Type;
use welds::migrations::{Manual, create_table};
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
    let m = Manual::up(
        "CREATE TABLE cards(
        id INTEGER PRIMARY KEY,
        code,
        quantity INTEGER,
        deck_id INTEGER,
        FOREIGN KEY(deck_id) REFERENCES decks(id)
        )",
    );

    Ok(MigrationStep::new("create_cards_table", m))
}

fn create_deck(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("decks")
        .id(|c| c("id", Type::Int))
        .column(|c| c("name", Type::String));

    Ok(MigrationStep::new("create_decks_table", m))
}

fn create_official_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("offical_cards")
        .id(|c| c("id", Type::String))
        .column(|c| c("name_en", Type::String))
        .column(|c| c("name_jp", Type::String));

    Ok(MigrationStep::new("create_official_cards", m))
}
