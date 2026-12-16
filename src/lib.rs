use sea_orm::Database;

mod database;
mod routes;
mod utils;
use routes::create_route;
use tokio::net::TcpListener;
pub async fn run(database_url: &str) {
    let database = Database::connect(database_url).await.unwrap();
    let app = create_route(database).await;
    let listener = TcpListener::bind("0.0.0.0::3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
