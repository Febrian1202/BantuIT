use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{enums::NotificationType, models::Notification},
};

#[async_trait]
pub trait NotificationRepo: Send + Sync {
    async fn create_notification(
        &self,
        conn: &mut PgConnection,
        notif_id: Uuid,
        user_id: Uuid,
        r#type: NotificationType,
        data: Value,
    ) -> Result<Notification, AppError>;
}

pub type DynNotificationRepo = Arc<dyn NotificationRepo>;
