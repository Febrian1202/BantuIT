use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;

use crate::{common::AppError, domain::models::Asset};

#[async_trait]
pub trait AssetRepo: Send + Sync {
    async fn is_asset_id_exists(&self, id: &Uuid) -> Result<bool, AppError>;
    async fn get_asset_by_id(&self, id: Uuid) -> Result<Asset, AppError>;
    async fn find_asset_by_id(&self, id: Uuid) -> Result<Option<Asset>, AppError>;
    async fn get_asset_by_id_with_trashed(&self, id: Uuid) -> Result<Asset, AppError>;
}

pub type DynAssetRepo = Arc<dyn AssetRepo>;
