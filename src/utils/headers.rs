use axum::http::HeaderMap;

use crate::error::AppError;

pub fn header_value(headers: &HeaderMap, name: &'static str) -> Result<String, AppError> {
    let value = headers.get(name).ok_or(AppError::MissingHeader(name))?;
    value
        .to_str()
        .map(str::to_owned)
        .map_err(|_| AppError::InvalidHeader(name))
}

pub fn optional_header_value(
    headers: &HeaderMap,
    name: &'static str,
) -> Result<Option<String>, AppError> {
    match headers.get(name) {
        Some(value) => value
            .to_str()
            .map(|v| Some(v.to_owned()))
            .map_err(|_| AppError::InvalidHeader(name)),
        None => Ok(None),
    }
}
