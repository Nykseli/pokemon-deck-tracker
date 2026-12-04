use welds::WeldsModel;

#[derive(Debug, WeldsModel)]
#[welds(table = "official_cards")]
#[welds(HasMany(cards, Card, "cards"))]
pub struct OfficialCard {
    #[welds(primary_key)]
    pub id: i32,
    pub set: String,
    pub name: String,
    pub number: Option<String>,
    pub rarity: Option<String>,
    pub released: String,
    pub picture: Option<String>,
    pub card_type: String,
}

#[derive(Debug, WeldsModel)]
#[welds(table = "owned_cards")]
pub struct OwnedCard {
    #[welds(primary_key)]
    pub id: i32,
    pub set: String,
    pub name: String,
    pub number: Option<String>,
    pub rarity: Option<String>,
    pub released: String,
    pub picture: Option<String>,
    pub card_type: String,
}

#[derive(Debug, WeldsModel)]
#[welds(table = "cards")]
#[welds(BelongsTo(official_card, OfficialCard, "official_card_id"))]
pub struct Card {
    #[welds(primary_key)]
    pub id: i32,
    pub code: String,
    pub quantity: i32,
    pub deck_id: i32,
    pub official_card_id: i32,
}
