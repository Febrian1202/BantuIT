use async_trait::async_trait;
use sqlx::{PgConnection, PgPool, query_file_as, query_file_scalar};
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{
        models::{Ticket, ticket::CreateTicketRow},
        repositories::ticket::TicketRepo,
    },
};

#[derive(Clone)]
pub struct TicketRepository {
    pool: PgPool,
}

impl TicketRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TicketRepo for TicketRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Ticket, AppError> {
        let ticket = sqlx::query_file_as!(Ticket, "./src/sql/ticket/get_ticket_by_id.sql", id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)?;

        Ok(ticket)
    }

    async fn create_ticket(
        &self,
        conn: &mut PgConnection,
        data: CreateTicketRow,
    ) -> Result<Ticket, AppError> {
        let inserted_ticket = query_file_as!(
            Ticket,
            "./src/sql/ticket/create_ticket.sql",
            data.id,
            data.title,
            data.ticket_number,
            data.description,
            data.category_id,
            data.priority_id,
            data.status_id,
            data.reporter_id,
            data.department_id,
            data.asset_id,
            data.sla_duration_minutes,
            data.sla_deadline,
            data.now,
        )
        .fetch_one(conn)
        .await?;

        Ok(inserted_ticket)
    }

    async fn get_next_ticket_number(&self, conn: &mut PgConnection) -> Result<i64, AppError> {
        let nextval = query_file_scalar!("./src/sql/ticket/get_next_val_ticket_number.sql")
            .fetch_one(conn)
            .await?;
        Ok(nextval)
    }

    async fn update_ticket_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        title: String,
        description: String,
        category_id: i32,
    ) -> Result<Ticket, AppError> {
        let ticket = sqlx::query_file_as!(
            Ticket,
            "./src/sql/ticket/update_ticket_by_id.sql",
            ticket_id,
            title,
            description,
            category_id
        )
        .fetch_one(conn)
        .await?;

        Ok(ticket)
    }

    async fn soft_delete_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
    ) -> Result<(), AppError> {
        sqlx::query_file!("./src/sql/ticket/soft_delete_by_id.sql", ticket_id)
            .execute(conn)
            .await?;

        Ok(())
    }
}
