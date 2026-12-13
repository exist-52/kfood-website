use axum::Extension;
use axum::Router;
use axum::routing::*;
use sea_orm::DatabaseConnection;
mod guard;
mod hello;
pub async fn create_route(database: DatabaseConnection) -> Router {
    Router::new()
        .route("/test", get(hello::greet))
        .layer(Extension(database))
}
