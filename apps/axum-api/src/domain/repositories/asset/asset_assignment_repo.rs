use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;

use crate::common::AppError;

#[async_trait]
pub trait AssetAssignmentRepo: Send + Sync {
    async fn is_asset_belongs_to_user(
        &self,
        user_id: &Uuid,
        asset_id: &Uuid,
    ) -> Result<bool, AppError>;
}

pub type DynAssetAssignmentRepo = Arc<dyn AssetAssignmentRepo>;
