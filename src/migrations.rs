use welds::errors::Result;

use welds::migrations::create_table;
use welds::migrations::types::Type;
use welds::{
    TransactStart,
    connections::any::AnyClient,
    migrations::{MigrationStep, TableState, up},
};

pub(crate) async fn run_migrations(client: AnyClient) -> Result<()>
where
    AnyClient: TransactStart,
{
    up(&client, &[create_cards]).await?;

    Ok(())
}

fn create_cards(_: &TableState) -> Result<MigrationStep> {
    let m = create_table("cards")
        .id(|c| c("id", Type::Int))
        .column(|c| c("code", Type::String).create_unique_index())
        .column(|c| c("quantity", Type::IntSmall));

    Ok(MigrationStep::new("create_cards_table", m))
}
