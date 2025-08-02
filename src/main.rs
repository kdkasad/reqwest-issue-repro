use std::time::Duration;

use reqwest::Client;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let client = Client::builder().timeout(Duration::from_secs(60)).build().unwrap();

    tokio::time::pause();
    let result = client.head("https://kasad.com").send().await;
    println!("{result:?}");
}
