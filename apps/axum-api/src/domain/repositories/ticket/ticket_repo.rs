use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::models::{
        Ticket,
        ticket::{CreateTicketRow, TicketFilter, TicketListRow},
    },
};
use async_trait::async_trait;

#[async_trait]
pub trait TicketRepo: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Ticket, AppError>;
    async fn create_ticket(
        &self,
        conn: &mut PgConnection,
        data: CreateTicketRow,
    ) -> Result<Ticket, AppError>;
    async fn get_next_ticket_number(&self, conn: &mut PgConnection) -> Result<i64, AppError>;
    async fn update_ticket_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        title: String,
        description: String,
        category_id: i32,
    ) -> Result<Ticket, AppError>;
    async fn soft_delete_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
    ) -> Result<(), AppError>;
    async fn paginate_tickets(
        &self,
        filter: &TicketFilter,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<TicketListRow>, i64), AppError>;
    async fn find_by_id_for_update(
        &self,
        conn: &mut PgConnection,
        id: Uuid,
    ) -> Result<Ticket, AppError>;
    async fn update_transition_state(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        status_to: i32,
        tech_id: Option<Uuid>,
        resolved_at: Option<DateTime<Utc>>,
        closed_at: Option<DateTime<Utc>>,
    ) -> Result<Ticket, AppError>;
}

pub type DynTicketRepo = Arc<dyn TicketRepo>;
