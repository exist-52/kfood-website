use axum::Extension;
use axum::Router;
use axum::middleware;
use axum::routing::*;
use sea_orm::DatabaseConnection;
mod guard;
mod hello;

pub async fn create_route(database: DatabaseConnection) -> Router {
    Router::new()
        .route("/test", get(hello::greet))
        .route_layer(middleware::from_fn(guard::guard))
        .layer(Extension(database))
}
