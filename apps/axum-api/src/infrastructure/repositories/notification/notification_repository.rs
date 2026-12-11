use async_trait::async_trait;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{
        enums::NotificationType, models::Notification, repositories::notification::NotificationRepo,
    },
};

pub struct NotificationRepository {
    pool: PgPool,
}

impl NotificationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NotificationRepo for NotificationRepository {
    async fn create_notification(
        &self,
        conn: &mut PgConnection,
        notif_id: Uuid,
        user_id: Uuid,
        r#type: NotificationType,
        data: Value,
    ) -> Result<Notification, AppError> {
        let type_str: &'static str = r#type.into();

        let notif = sqlx::query_file_as!(
            Notification,
            "./src/sql/notification/create_notif.sql",
            notif_id,
            user_id,
            type_str,
            data
        )
        .fetch_one(conn)
        .await?;

        Ok(notif)
    }
}
