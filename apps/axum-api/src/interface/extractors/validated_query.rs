use std::collections::HashMap;

use axum::{
    extract::{FromRequestParts, Query, rejection::QueryRejection},
    http::request::Parts,
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::common::AppError;

pub struct ValidatedQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send + 'static,
    S: Send + Sync,
{
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(data) =
            Query::<T>::from_request_parts(parts, state)
                .await
                .map_err(|_: QueryRejection| {
                    let mut errs = HashMap::new();
                    errs.insert("query".into(), vec!["Parameter query tidak valid.".into()]);
                    AppError::ValidationError(errs)
                })?;

        data.validate().map_err(|validation_errors| {
            let mut field_errors: HashMap<String, Vec<String>> = HashMap::new();
            for (field, err_vec) in validation_errors.field_errors() {
                let messages: Vec<String> = err_vec
                    .iter()
                    .map(|e| {
                        e.message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| {
                                format!("Field {} tidak memenuhi kriteria validasi.", field)
                            })
                    })
                    .collect();
                field_errors.insert(field.to_string(), messages);
            }
            AppError::ValidationError(field_errors)
        })?;

        Ok(ValidatedQuery(data))
    }
}
