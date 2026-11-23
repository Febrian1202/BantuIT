use async_trait::async_trait;
use sqlx::{PgConnection, PgPool, query_file_as};
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{models::TicketHistory, repositories::ticket::TicketHistoryRepo},
};

pub struct TicketHistoryRepository {
    pool: PgPool,
}

impl TicketHistoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TicketHistoryRepo for TicketHistoryRepository {
    async fn create_history(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        user_id: Uuid,
        field_changed: String,
        old_value: Option<String>,
        new_value: Option<String>,
    ) -> Result<TicketHistory, AppError> {
        let inserted = query_file_as!(
            TicketHistory,
            "./src/sql/ticket/history/create_history.sql",
            user_id,
            ticket_id,
            field_changed,
            old_value,
            new_value
        )
        .fetch_one(conn)
        .await?;
        Ok(inserted)
    }

    async fn find_history_by_id(&self, id: Uuid) -> Result<Option<TicketHistory>, AppError> {
        let history = query_file_as!(
            TicketHistory,
            "./src/sql/ticket/history/find_history_by_id.sql",
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(history)
    }
}
