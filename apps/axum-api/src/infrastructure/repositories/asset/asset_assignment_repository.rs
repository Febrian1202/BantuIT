use async_trait::async_trait;
use sqlx::{PgPool, query_file_scalar};
use uuid::Uuid;

use crate::{common::AppError, domain::repositories::asset::AssetAssignmentRepo};

pub struct AssetAssignmentRepository {
    pool: PgPool,
}

impl AssetAssignmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AssetAssignmentRepo for AssetAssignmentRepository {
    async fn is_asset_belongs_to_user(
        &self,
        user_id: &Uuid,
        asset_id: &Uuid,
    ) -> Result<bool, AppError> {
        let is_belongs = query_file_scalar!(
            "./src/sql/asset/is_asset_belongs_to_user.sql",
            user_id,
            asset_id
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(is_belongs)
    }
}
