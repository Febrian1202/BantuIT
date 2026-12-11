use std::collections::HashSet;

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{
        enums::NotificationType,
        models::{Notification, User},
        repositories::notification::DynNotificationRepo,
    },
};

#[derive(Clone)]
pub struct NotificationService {
    repo: DynNotificationRepo,
}

impl NotificationService {
    pub fn new(repo: DynNotificationRepo) -> Self {
        Self { repo }
    }

    pub async fn notify(
        &self,
        conn: &mut PgConnection,
        recipient: User,
        r#type: NotificationType,
        data: Value,
    ) -> Result<Notification, AppError> {
        let id = Uuid::now_v7();
        let notif = self
            .repo
            .create_notification(conn, id, recipient.id, r#type, data)
            .await?;
        Ok(notif)
    }

    pub async fn notify_many(
        &self,
        conn: &mut PgConnection,
        recipients: Vec<User>,
        r#type: NotificationType,
        data: Value,
        actor: Option<User>,
    ) -> Result<(), AppError> {
        let actor_id = actor.as_ref().map(|u| &u.id);

        let mut seen_ids = HashSet::new();
        let unique_recipients: Vec<User> = recipients
            .into_iter()
            .filter(|user| actor_id != Some(&user.id) && seen_ids.insert(user.id.clone()))
            .collect();

        for recipient in unique_recipients {
            self.notify(conn, recipient, r#type, data.clone()).await?;
        }

        Ok(())
    }
}
