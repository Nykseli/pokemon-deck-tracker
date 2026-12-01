use welds::WeldsModel;

#[derive(Debug, WeldsModel)]
#[welds(table = "offical_cards")]
pub struct OfficialCard {
    #[welds(primary_key)]
    pub id: i32,
    pub set: String,
    pub name: String,
    pub number: Option<String>,
    pub rarity: Option<String>,
    pub released: String,
    pub picture: Option<String>,
}
