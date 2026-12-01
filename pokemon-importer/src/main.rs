#[tokio::main]
async fn main() {
    let body = reqwest::get("https://pokemon.cardcorpus.com/v1/cards/english.json")
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    println!("{body}");
}
