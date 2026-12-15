use crate::utils::custom_err::AppErr::{BadRequest, InternalServerError, NotFound, Unauthorized};
use axum::{Json, http::StatusCode, response::IntoResponse};
use sea_orm::DbErr;
use serde_json::json;

pub enum AppErr {
    BadRequest(String),
    NotFound(String), //when invoking the enum, we will give it a string message
    InternalServerError(String),
    Unauthorized(String),
    Custom(StatusCode, String),
}

impl IntoResponse for AppErr {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            // <- this one
            BadRequest(msg) => (StatusCode::BAD_REQUEST, msg), //that message is put here and then
            //assigned to the message in that tuple up there
            NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            InternalServerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppErr::Custom(status, msg) => (status, msg),
        };
        let body = Json(json!({ //<- that same message becomes a jsonbody here so it
            //can be returned as a response.
            "error": message,
        }));

        (status, body).into_response()
    }
}

impl From<sea_orm::DbErr> for AppErr {
    fn from(err: DbErr) -> Self {
        //this will print the error only on the server . the client must not see that. cuz that error is
        //from the database.
        eprintln!("Database error: {err:?}");
        AppErr::InternalServerError("Database Error".into()) //this error will be sent as response
        //only stating that there is a db error.
    }
}
