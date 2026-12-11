use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, query_file_as, query_file_scalar};
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{
        enums::TechnicianFilter,
        models::{
            Ticket,
            ticket::{CreateTicketRow, TicketFilter, TicketListRow},
        },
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

    fn apply_ticket_filters(qb: &mut QueryBuilder<Postgres>, filter: &TicketFilter) {
        if let Some(ref search) = filter.search {
            let escaped = search
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            let pattern = format!("%{escaped}%");

            qb.push(" AND (t.ticket_number ILIKE ")
                .push_bind(pattern.clone())
                .push(" ESCAPE '\\' OR t.title ILIKE ")
                .push_bind(pattern)
                .push(" ESCAPE '\\')");
        };

        if !filter.status_ids.is_empty() {
            qb.push(" AND t.status_id = ANY(")
                .push_bind(filter.status_ids.clone())
                .push(")");
        }

        if !filter.priority_ids.is_empty() {
            qb.push(" AND t.priority_id = ANY(")
                .push_bind(filter.priority_ids.clone())
                .push(")");
        }

        if !filter.category_ids.is_empty() {
            qb.push(" AND t.category_id = ANY(")
                .push_bind(filter.category_ids.clone())
                .push(")");
        }

        if let Some(ref tech) = filter.technician {
            match tech {
                TechnicianFilter::Unassigned => {
                    qb.push(" AND t.technician_id IS NULL");
                }
                TechnicianFilter::Id(tech_id) => {
                    qb.push(" AND t.technician_id = ").push_bind(*tech_id);
                }
            }
        }

        if let Some(reporter_id) = filter.reporter_id {
            qb.push(" AND t.reporter_id = ").push_bind(reporter_id);
        }

        if let Some(dept_id) = filter.department_id {
            qb.push(" AND t.department_id = ").push_bind(dept_id);
        }

        if let Some(asset_id) = filter.asset_id {
            qb.push(" AND t.asset_id = ").push_bind(asset_id);
        }

        if let Some(ref sla_status) = filter.sla_status {
            if sla_status == "breached" {
                qb.push(
                    " AND (t.sla_breached = TRUE OR (ts.is_closed = FALSE AND
                    t.sla_deadline IS NOT NULL AND t.sla_deadline < NOW()))",
                );
            } else if sla_status == "on_track" {
                qb.push(
                    " AND (t.sla_breached = FALSE AND (ts.is_closed = TRUE OR
                    t.sla_deadline IS NULL OR t.sla_deadline >= NOW()))",
                );
            }
        }

        if let Some(from) = filter.created_from {
            qb.push(" AND t.created_at >= ").push_bind(from);
        }

        if let Some(to) = filter.created_to {
            qb.push(" AND t.created_at <= ").push_bind(to);
        }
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

    async fn paginate_tickets(
        &self,
        filter: &TicketFilter,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<TicketListRow>, i64), AppError> {
        // Query COUNT(*)
        let mut count_qb: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
            SELECT COUNT(*)
            FROM tickets t
            JOIN ticket_statuses ts ON ts.id = t.status_id
            WHERE t.deleted_at IS NULL
            "#,
        );
        Self::apply_ticket_filters(&mut count_qb, filter);

        // Query SELECT + JOIN relasi
        let mut data_qb: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
            SELECT
                t.id,
                t.ticket_number,
                t.title,
                t.status_id,
                ts.name AS status_name,
                ts.is_closed AS status_is_closed,
                t.priority_id,
                tp.name AS priority_name,
                tp.sla_minutes AS priority_sla_minutes,
                t.category_id,
                tc.name AS category_name,
                t.reporter_id,
                rep.full_name AS reporter_full_name,
                t.technician_id,
                tech.full_name AS technician_full_name,
                t.sla_deadline,
                t.sla_breached,
                t.created_at
            FROM tickets t
            JOIN ticket_statuses ts ON ts.id = t.status_id 
            JOIN ticket_priorities tp ON tp.id = t.priority_id
            JOIN ticket_categories tc ON tc.id = t.category_id
            JOIN users rep ON rep.id = t.reporter_id
            LEFT JOIN users tech ON tech.id = t.technician_id
            WHERE t.deleted_at IS NULL
            "#,
        );
        Self::apply_ticket_filters(&mut data_qb, filter);

        // Sorting
        let sort_col = match filter.sort_by.as_str() {
            "updated_at" => "t.updated_at",
            "sla_deadline" => "t.sla_deadline",
            "priority_id" => "t.priority_id",
            "status_id" => "t.status_id",
            "ticket_number" => "t.ticket_number",
            _ => "t.created_at",
        };
        let sort_dir = if filter.sort_dir == "asc" {
            "ASC"
        } else {
            "DESC"
        };

        data_qb
            .push(" ORDER BY ")
            .push(sort_col)
            .push(" ")
            .push(sort_dir)
            .push(" LIMIT ")
            .push_bind(limit)
            .push(" OFFSET ")
            .push_bind(offset);

        let count_fut = count_qb.build_query_scalar::<i64>().fetch_one(&self.pool);
        let rows_fut = data_qb
            .build_query_as::<TicketListRow>()
            .fetch_all(&self.pool);

        let (total, rows) = tokio::try_join!(count_fut, rows_fut)?;

        Ok((rows, total))
    }

    async fn find_by_id_for_update(
        &self,
        conn: &mut PgConnection,
        id: Uuid,
    ) -> Result<Ticket, AppError> {
        Ok(
            sqlx::query_file_as!(Ticket, "./src/sql/ticket/find_by_id_for_update.sql", id)
                .fetch_one(conn)
                .await?,
        )
    }

    async fn update_transition_state(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        status_to: i32,
        tech_id: Option<Uuid>,
        resolved_at: Option<DateTime<Utc>>,
        closed_at: Option<DateTime<Utc>>,
    ) -> Result<Ticket, AppError> {
        let updated_ticket = sqlx::query_file_as!(
            Ticket,
            "./src/sql/ticket/update_transition_state.sql",
            ticket_id,
            status_to,
            tech_id,
            resolved_at,
            closed_at
        )
        .fetch_one(conn)
        .await?;

        Ok(updated_ticket)
    }
}
