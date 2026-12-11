use chrono::Utc;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    application::{
        dtos::{TicketResponse, TicketStatusRequest},
        services::{
            audit::{AuditEntry, AuditLogger},
            notification::notification_service::NotificationService,
            ticket::TicketService,
        },
    },
    common::AppError,
    domain::{
        authorization::{TicketTransitionMatrix, resolve_ticket_actors},
        enums::{AuditAction, AuditModule, NotificationType, TicketActor, TicketStatusName},
        models::{Ticket, User},
        repositories::{
            ticket::{
                DynTicketCommentRepo, DynTicketHistoryRepo, DynTicketRepo, DynTicketStatusRepo,
            },
            user::DynUserRepo,
        },
    },
    interface::extractors::ClientInfo,
};

#[derive(Clone)]
pub struct TicketStatusService {
    pool: PgPool,
    ticket_repo: DynTicketRepo,
    status_repo: DynTicketStatusRepo,
    history_repo: DynTicketHistoryRepo,
    comment_repo: DynTicketCommentRepo,
    user_repo: DynUserRepo,
    ticket_service: TicketService,
    notif_service: NotificationService,
    audit_logger: AuditLogger,
}

impl TicketStatusService {
    pub fn new(
        pool: PgPool,
        status_repo: DynTicketStatusRepo,
        ticket_repo: DynTicketRepo,
        history_repo: DynTicketHistoryRepo,
        comment_repo: DynTicketCommentRepo,
        user_repo: DynUserRepo,
        ticket_service: TicketService,
        notif_service: NotificationService,
        audit_logger: AuditLogger,
    ) -> Self {
        Self {
            pool,
            status_repo,
            ticket_repo,
            history_repo,
            comment_repo,
            user_repo,
            ticket_service,
            notif_service,
            audit_logger,
        }
    }

    pub async fn transition(
        &self,
        data: TicketStatusRequest,
        ticket: Ticket,
        actor: User,
        client: ClientInfo,
    ) -> Result<TicketResponse, AppError> {
        self.status_repo
            .find_by_id(data.status_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_error("status_id", "Status yang dipilih tidak valid.")
            })?;

        if let Some(expect_status_id) = data.expected_status_id {
            self.status_repo
                .find_by_id(expect_status_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error(
                        "expected_status_id",
                        "Expected status yang dipilih tidak valid.",
                    )
                })?;
        };

        // Begin transaction
        let mut tx = self.pool.begin().await?;
        let locked_ticket = self
            .ticket_repo
            .find_by_id_for_update(&mut tx, ticket.id)
            .await?;

        let from = TicketStatusName::from_id(locked_ticket.status_id)?;
        let to = TicketStatusName::from_id(data.status_id)?;

        if from.label() == to.label() {
            return Err(AppError::validation_error(
                "status_id",
                &format!(
                    "Status tidak dapat diubah dari {} ke {}.",
                    from.label(),
                    to.label()
                ),
            ));
        }

        if let Some(expect_id) = data.expected_status_id
            && expect_id != locked_ticket.status_id
        {
            return Err(AppError::state_conflict(
                "Ticket status has changed since it was loaded. Please refresh and try again.",
            ));
        };

        let actors = resolve_ticket_actors(&locked_ticket, &actor);
        let mut legal = false;
        let mut is_self_assign = false;

        for role in actors {
            if TicketTransitionMatrix::allows(from, to, &[role]) {
                legal = true;
                is_self_assign = role == TicketActor::AnyTechnician;
                break;
            }
        }

        if !legal {
            return Err(AppError::validation_error(
                "status_id",
                &format!(
                    "Status tidak dapat diubah dari {} ke {}.",
                    from.label(),
                    to.label()
                ),
            ));
        }

        if to == TicketStatusName::Assigned {
            return Err(AppError::validation_error(
                "status_id",
                &format!(
                    "Status tidak dapat diubah dari {} ke {} melalui endpoint ini.",
                    from.label(),
                    to.label()
                ),
            ));
        }

        let updated_ticket = self
            .apply_transition(
                &mut tx,
                locked_ticket.clone(),
                from,
                to,
                data,
                actor.clone(),
                is_self_assign,
                client,
            )
            .await?;

        // Commit transaction
        tx.commit().await?;

        let fresh_ticket = self
            .ticket_service
            .show_ticket(updated_ticket, actor)
            .await?;

        Ok(fresh_ticket)
    }

    async fn apply_transition(
        &self,
        conn: &mut PgConnection,
        mut ticket: Ticket,
        from: TicketStatusName,
        to: TicketStatusName,
        data: TicketStatusRequest,
        actor: User,
        is_self_assign: bool,
        client: ClientInfo,
    ) -> Result<Ticket, AppError> {
        let now = Utc::now();
        let note = data
            .note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        // Batalkan transisi ke CLOSED tanpa note
        if to == TicketStatusName::Closed && from != TicketStatusName::Resolved && note.is_none() {
            return Err(AppError::validation_error(
                "status_id",
                &format!(
                    "Status tidak dapat diubah dari {} ke CLOSED tanpa alasan. Sertakan note untuk membatalkan ticket.",
                    from.label()
                ),
            ));
        }

        let mut old_technician: Option<User> = None;
        if let Some(tech_id) = ticket.technician_id {
            old_technician = self.user_repo.get_user_by_id(tech_id).await.ok();
        }

        // target IN_PROGRESS, handle self-assign, start dan re-open
        if to == TicketStatusName::InProgress {
            if from == TicketStatusName::Open {
                if !is_self_assign {
                    return Err(Self::fail_technician_required(from.label(), to.label()));
                }

                self.write_history(
                    conn,
                    ticket.id,
                    actor.id,
                    "technician_id".to_string(),
                    None,
                    Some(actor.full_name.clone()),
                )
                .await?;
                ticket.technician_id = Some(actor.id);
            } else if from == TicketStatusName::Resolved {
                self.write_history(
                    conn,
                    ticket.id,
                    actor.id,
                    "resolved_at".to_string(),
                    ticket.resolved_at.map(|dt| dt.to_rfc3339()),
                    None,
                )
                .await?;
                ticket.resolved_at = None;
            } else if ticket.technician_id == None {
                return Err(Self::fail_technician_required(from.label(), to.label()));
            }
        }

        // Target Resolved: catat resolved_at
        if to == TicketStatusName::Resolved {
            if ticket.technician_id.is_none() {
                return Err(Self::fail_technician_required(from.label(), to.label()));
            }
            self.write_history(
                conn,
                ticket.id,
                actor.id,
                "resolved_at".to_string(),
                None,
                Some(now.to_rfc3339()),
            )
            .await?;
            ticket.resolved_at = Some(now);
        }

        // Target CLOSED
        if to == TicketStatusName::Closed {
            self.write_history(
                conn,
                ticket.id,
                actor.id,
                "closed_at".to_string(),
                None,
                Some(now.to_rfc3339()),
            )
            .await?;
            ticket.closed_at = Some(now);
        }

        // Target OPEN
        if to == TicketStatusName::Open {
            self.write_history(
                conn,
                ticket.id,
                actor.id,
                "technician_id".to_string(),
                old_technician.as_ref().map(|u| u.full_name.clone()),
                None,
            )
            .await?;
            ticket.technician_id = None;
        }

        self.write_history(
            conn,
            ticket.id,
            actor.id,
            "status_id".to_string(),
            Some(from.label().to_string()),
            Some(to.label().to_string()),
        )
        .await?;

        let updated_ticket = self
            .ticket_repo
            .update_transition_state(
                conn,
                ticket.id,
                to.id(),
                ticket.technician_id,
                ticket.resolved_at,
                ticket.closed_at,
            )
            .await?;

        // Simpan komentar
        self.store_note(conn, updated_ticket.id, actor.id, note)
            .await?;

        // Catat AuditLog
        let entry = AuditEntry {
            module_id: updated_ticket.id.to_string(),
            description: Some(Self::audit_description(
                from,
                to,
                updated_ticket.ticket_number.clone(),
            )),
            old_data: Some(json!({
                "status_id": from.label(),
            })),
            new_data: Some(json!({
                "status_id": to.label(),
            })),
        };

        self.audit_logger
            .log(
                conn,
                actor.id,
                Self::audit_action_for(from, to),
                AuditModule::Ticket,
                entry,
                client,
            )
            .await?;

        self.notify_transition(conn, &updated_ticket, old_technician, from, to, &actor)
            .await?;

        Ok(updated_ticket)
    }

    async fn notify_transition(
        &self,
        conn: &mut PgConnection,
        ticket: &Ticket,
        old_technician: Option<User>,
        from: TicketStatusName,
        to: TicketStatusName,
        actor: &User,
    ) -> Result<(), AppError> {
        let (notif_type, recipients, message): (NotificationType, Vec<User>, String) =
            match (from, to) {
                // Unassign
                (TicketStatusName::Assigned, TicketStatusName::Open) => (
                    NotificationType::TicketUnassigned,
                    old_technician.into_iter().collect(),
                    format!("Anda dilepas dari ticket #{}.", ticket.ticket_number),
                ),
                (TicketStatusName::Resolved, TicketStatusName::InProgress) => {
                    let tech_fut = async {
                        match ticket.technician_id {
                            Some(id) => Ok(self.user_repo.get_user_by_id(id).await.ok()),
                            None => Ok::<_, AppError>(None),
                        }
                    };
                    let managers_fut = self.user_repo.get_active_manager();

                    let (tech, mut recipients) = tokio::try_join!(tech_fut, managers_fut)?;
                    if let Some(t) = tech {
                        recipients.push(t);
                    }
                    (
                        NotificationType::TicketReopened,
                        recipients,
                        format!("Ticket #{} dibuka kembali.", ticket.ticket_number),
                    )
                }

                // Self-Assign
                (TicketStatusName::Open, TicketStatusName::InProgress) => {
                    let reporter = self.user_repo.get_user_by_id(ticket.reporter_id).await.ok();
                    (
                        NotificationType::TicketSelfAssigned,
                        reporter.into_iter().collect(),
                        format!(
                            "Ticket #{} telah diambil oleh {}.",
                            ticket.ticket_number, actor.full_name
                        ),
                    )
                }

                // Resolve
                (_, TicketStatusName::Resolved) => {
                    let reporter = self.user_repo.get_user_by_id(ticket.reporter_id).await.ok();
                    (
                        NotificationType::TicketResolved,
                        reporter.into_iter().collect(),
                        format!("Ticket #{} telah diselesaikan.", ticket.ticket_number),
                    )
                }

                // Close
                (TicketStatusName::Resolved, TicketStatusName::Closed) => {
                    let tech = match ticket.technician_id {
                        Some(id) => self.user_repo.get_user_by_id(id).await.ok(),
                        None => None,
                    };
                    (
                        NotificationType::TicketClosed,
                        tech.into_iter().collect(),
                        format!("Ticket #{} telah ditutup.", ticket.ticket_number),
                    )
                }

                // Cancel
                (_, TicketStatusName::Closed) => {
                    let rep_fut = async {
                        Ok::<_, AppError>(
                            self.user_repo.get_user_by_id(ticket.reporter_id).await.ok(),
                        )
                    };
                    let tech_fut = async {
                        match ticket.technician_id {
                            Some(id) => Ok(self.user_repo.get_user_by_id(id).await.ok()),
                            None => Ok::<_, AppError>(None),
                        }
                    };
                    let (rep, tech) = tokio::try_join!(rep_fut, tech_fut)?;
                    let recipients: Vec<User> = rep.into_iter().chain(tech).collect();

                    (
                        NotificationType::TicketCancelled,
                        recipients,
                        format!("Ticket #{} telah dibatalkan.", ticket.ticket_number),
                    )
                }

                // Default
                _ => {
                    let reporter = self.user_repo.get_user_by_id(ticket.reporter_id).await.ok();
                    (
                        NotificationType::TicketStatusChanged,
                        reporter.into_iter().collect(),
                        format!(
                            "Status ticket #{} menjadi {}.",
                            ticket.ticket_number,
                            to.label()
                        ),
                    )
                }
            };

        self.notify_recipients(conn, recipients, notif_type, ticket, actor, message)
            .await
    }

    async fn notify_recipients(
        &self,
        conn: &mut PgConnection,
        recipients: Vec<User>,
        notif_type: NotificationType,
        ticket: &Ticket,
        actor: &User,
        message: String,
    ) -> Result<(), AppError> {
        if recipients.is_empty() {
            return Ok(());
        }

        let payload = json!({
            "ticket_id": ticket.id,
            "ticket_number": ticket.ticket_number,
            "title": ticket.title,
            "actor_name": actor.full_name,
            "message": message,
            "url": format!("/tickets/{}", ticket.id),
        });

        self.notif_service
            .notify_many(conn, recipients, notif_type, payload, Some(actor.clone()))
            .await
    }

    fn fail_technician_required(from_label: &str, to_label: &str) -> AppError {
        AppError::validation_error(
            "status_id",
            &format!(
                "Status tidak dapat diubah dari {} ke {} karena belum ada teknisi yang ditugaskan.",
                from_label, to_label
            ),
        )
    }

    async fn write_history(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        actor_id: Uuid,
        field: String,
        old: Option<String>,
        new: Option<String>,
    ) -> Result<(), AppError> {
        self.history_repo
            .create_history(conn, ticket_id, actor_id, field, old, new)
            .await?;

        Ok(())
    }

    fn audit_description(
        from: TicketStatusName,
        to: TicketStatusName,
        ticket_number: String,
    ) -> String {
        return match (from, to) {
            (TicketStatusName::Assigned, TicketStatusName::Open) => format!(
                "Ticket #{} dilepas dari teknisi (ASSIGNED -> OPEN).",
                ticket_number
            ),
            (TicketStatusName::Open, TicketStatusName::InProgress) => format!(
                "Technician mengambil alih ticket #{ticket_number} dari OPEN ke IN_PROGRESS."
            ),
            (TicketStatusName::Resolved, TicketStatusName::InProgress) => {
                format!("Ticket #{ticket_number} dibuka kembali (RESOLVED -> IN_PROGRESS).")
            }
            (_, TicketStatusName::InProgress) => format!(
                "Status ticket #{} diubah dari {} ke IN_PROGRESS.",
                ticket_number,
                from.label()
            ),
            (_, TicketStatusName::Resolved) => {
                format!("Ticket #{ticket_number} diselesaikan (IN_PROGRESS -> RESOLVED).")
            }
            (TicketStatusName::Resolved, _) => {
                format!("Ticket #{ticket_number} ditutup (RESOLVED -> CLOSED).")
            }
            _ => format!(
                "Ticket #{} dibatalkan ({} -> CLOSED).",
                ticket_number,
                from.label()
            ),
        };
    }

    fn audit_action_for(from: TicketStatusName, to: TicketStatusName) -> AuditAction {
        match (from, to) {
            (TicketStatusName::Assigned, TicketStatusName::Open) => AuditAction::Unassign,
            (TicketStatusName::Open, TicketStatusName::InProgress) => AuditAction::SelfAssign,
            (TicketStatusName::Resolved, TicketStatusName::InProgress) => AuditAction::Reopen,
            (_, TicketStatusName::InProgress) => AuditAction::StatusChange,
            (_, TicketStatusName::Resolved) => AuditAction::Resolve,
            (TicketStatusName::Resolved, _) => AuditAction::Close,
            _ => AuditAction::Cancel,
        }
    }

    async fn store_note(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        actor_id: Uuid,
        body: Option<String>,
    ) -> Result<(), AppError> {
        let trimmed_body = body
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        if let Some(b) = trimmed_body {
            self.comment_repo
                .create_comment(conn, ticket_id, actor_id, b)
                .await?;
        }

        Ok(())
    }
}
