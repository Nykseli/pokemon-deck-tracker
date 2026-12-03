use welds::WeldsModel;

#[derive(Debug, WeldsModel)]
#[welds(table = "official_cards")]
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
