use async_trait::async_trait;
use sqlx::{PgPool, query_file_as, query_file_scalar};
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{enums::AssetStatus, models::Asset, repositories::asset::AssetRepo},
};

pub struct AssetRepository {
    pool: PgPool,
}

impl AssetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AssetRepo for AssetRepository {
    async fn is_asset_id_exists(&self, id: &Uuid) -> Result<bool, AppError> {
        let exists = query_file_scalar!("./src/sql/asset/is_asset_id_exists.sql", id)
            .fetch_one(&self.pool)
            .await?;
        Ok(exists)
    }

    async fn get_asset_by_id(&self, id: Uuid) -> Result<Asset, AppError> {
        let asset = query_file_as!(Asset, "./src/sql/asset/get_asset_by_id.sql", id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(asset)
    }

    async fn find_asset_by_id(&self, id: Uuid) -> Result<Option<Asset>, AppError> {
        let asset = query_file_as!(Asset, "./src/sql/asset/find_asset_by_id.sql", id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(asset)
    }

    async fn get_asset_by_id_with_trashed(&self, id: Uuid) -> Result<Asset, AppError> {
        let asset = sqlx::query_file_as!(
            Asset,
            "./src/sql/asset/get_asset_by_id_with_trashed.sql",
            id
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(asset)
    }
}
