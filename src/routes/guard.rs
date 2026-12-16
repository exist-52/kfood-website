use crate::database::users::{self, Entity};
use crate::utils::custom_err::AppErr;
use crate::utils::jwt::is_valid;
use axum::middleware::Next;
use axum::{
    Extension,
    body::Body,
    http::{HeaderMap, Request},
    response::Response,
};
use sea_orm::DatabaseConnection;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
pub async fn guard(
    header: HeaderMap,
    Extension(database): Extension<DatabaseConnection>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, AppErr> {
    let auth_header = header
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or(AppErr::Unauthorized("Log in to continue".to_owned()))?;
    let token: &str = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        return Err(AppErr::Unauthorized("Log in to continue".to_string()));
    };
    let user = if let Some(db_user) = Entity::find()
        .filter(users::Column::Token.eq(Some(token)))
        .one(&database)
        .await
        .map_err(|err| AppErr::from(err))?
    {
        db_user
    } else {
        return Err(AppErr::Unauthorized("Log in to continue".to_string()));
    };
    is_valid(token)?;
    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}
