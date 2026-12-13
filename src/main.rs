use backend::run;
use dotenv::dotenv;
use dotenvy_macro::dotenv;
#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = dotenv!("DATABASE_URL");
    run(database_url).await;
}
