use chrono::Utc;
use serde_json::to_value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{
            CreateTicketRequest, TicketAssetInfo, TicketCategoryInfo, TicketDepartmentInfo,
            TicketPriorityInfo, TicketReporterInfo, TicketResponse, TicketStatusInfo,
        },
        services::{
            audit::{AuditEntry, AuditLogger},
            sla::SlaService,
        },
    },
    common::AppError,
    domain::{
        authorization::resolve_ticket_actors,
        enums::{
            AssetStatus::{Lost, Retired},
            AuditAction::Create,
            AuditModule, TicketActor,
            TicketStatusName::{self, Open},
        },
        models::{
            Asset, Department, Ticket, TicketCategory, TicketPriority, User,
            ticket::CreateTicketRow,
        },
        repositories::{
            asset::{DynAssetAssignmentRepo, DynAssetRepo},
            department::DynDepartmentRepo,
            ticket::{
                DynTicketCategoryRepo,
                DynTicketHistoryRepo,
                DynTicketPriorityRepo,
                DynTicketRepo,
                // DynTicketStatusRepo,
            },
        },
    },
    interface::extractors::ClientInfo,
};

#[derive(Clone)]
pub struct TicketService {
    ticket_repo: DynTicketRepo,
    category_repo: DynTicketCategoryRepo,
    priority_repo: DynTicketPriorityRepo,
    asset_repo: DynAssetRepo,
    assignment_repo: DynAssetAssignmentRepo,
    // status_repo: DynTicketStatusRepo,
    history_repo: DynTicketHistoryRepo,
    department_repo: DynDepartmentRepo,
    audit_logger: AuditLogger,
    pool: PgPool,
}

impl TicketService {
    pub fn new(
        ticket_repo: DynTicketRepo,
        category_repo: DynTicketCategoryRepo,
        priority_repo: DynTicketPriorityRepo,
        asset_repo: DynAssetRepo,
        assignment_repo: DynAssetAssignmentRepo,
        // status_repo: DynTicketStatusRepo,
        history_repo: DynTicketHistoryRepo,
        department_repo: DynDepartmentRepo,
        audit_logger: AuditLogger,
        pool: PgPool,
    ) -> Self {
        Self {
            ticket_repo,
            category_repo,
            priority_repo,
            asset_repo,
            assignment_repo,
            // status_repo,
            history_repo,
            department_repo,
            audit_logger,
            pool,
        }
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Ticket, AppError> {
        self.ticket_repo.find_by_id(id).await
    }

    pub async fn create_ticket(
        &self,
        data: CreateTicketRequest,
        actor: User,
        client: ClientInfo,
    ) -> Result<TicketResponse, AppError> {
        let (category, priority, asset, department) = self
            .resolve_relations(
                &actor.id,
                data.category_id,
                data.priority_id,
                data.asset_id,
                actor.department_id,
            )
            .await?;

        let mut tx = self.pool.begin().await?;

        let now = Utc::now();

        let next_val = self.ticket_repo.get_next_ticket_number(&mut tx).await?;
        let ticket_number = format!("TCK-{:04}", next_val);

        let sla_deadline = SlaService::calculate_deadline(now, priority.sla_minutes);
        let sla_status =
            SlaService::resolve_sla_status(false, Some(sla_deadline), false, now).into();
        let sla_remaining_minutes =
            SlaService::remaining_minutes(Some(sla_deadline), None, None, now);

        let inserted_ticket = self
            .ticket_repo
            .create_ticket(
                &mut tx,
                CreateTicketRow {
                    id: Uuid::now_v7(),
                    title: data.title,
                    ticket_number,
                    description: data.description,
                    category_id: category.id,
                    priority_id: priority.id,
                    status_id: Open.id(),
                    reporter_id: actor.id,
                    department_id: actor.department_id,
                    asset_id: asset.as_ref().map(|a| a.id),
                    sla_duration_minutes: priority.sla_minutes,
                    sla_deadline: Some(sla_deadline),
                    now,
                },
            )
            .await?;

        self.history_repo
            .create_history(
                &mut tx,
                inserted_ticket.id,
                actor.id,
                "status_id".to_string(),
                None,
                Some(Open.label().to_string()),
            )
            .await?;

        let entry = AuditEntry {
            module_id: inserted_ticket.id.to_string(),
            description: Some(format!("Ticket #{} dibuat.", inserted_ticket.ticket_number)),
            old_data: None,
            new_data: to_value(&inserted_ticket).ok(),
        };

        self.audit_logger
            .log(
                &mut tx,
                actor.id,
                Create,
                AuditModule::Ticket,
                entry,
                client,
            )
            .await?;

        let available_actions = self.resolve_available_actions(&inserted_ticket, &actor);
        let editable_fields = self.resolve_editable_fields(&inserted_ticket, &actor);

        let response = TicketResponse {
            id: inserted_ticket.id,
            ticket_number: inserted_ticket.ticket_number,
            title: inserted_ticket.title,
            description: inserted_ticket.description,
            status: TicketStatusInfo {
                id: inserted_ticket.status_id,
                name: TicketStatusName::from_id(inserted_ticket.status_id)?
                    .label()
                    .to_string(),
            },
            asset: asset.map(|d| TicketAssetInfo {
                id: d.id,
                asset_tag: d.asset_tag,
                name: d.name,
                deleted: Some(d.deleted_at.is_some()),
            }),
            priority: TicketPriorityInfo {
                id: priority.id,
                name: priority.name,
                sla_minutes: priority.sla_minutes,
            },
            category: TicketCategoryInfo {
                id: category.id,
                name: category.name,
            },
            reporter: TicketReporterInfo {
                id: actor.id,
                full_name: actor.full_name.clone(),
                department: department.as_ref().map(|d| d.name.clone()),
            },
            department: department.map(|d| TicketDepartmentInfo {
                id: d.id,
                name: d.name,
            }),
            sla_duration_minutes: priority.sla_minutes,
            sla_deadline: Some(sla_deadline),
            sla_breached: false,
            sla_status,
            sla_remaining_minutes,
            resolved_at: None,
            technician: None,
            available_actions,
            editable_fields,
            closed_at: None,
            comments_count: 0,
            attachments_count: 0,
            created_at: inserted_ticket.created_at,
            updated_at: inserted_ticket.updated_at,
        };

        tx.commit().await?;
        Ok(response)
    }

    async fn resolve_relations(
        &self,
        user_id: &Uuid,
        category_id: i32,
        priority_id: i32,
        asset_id: Option<Uuid>,
        department_id: Option<i32>,
    ) -> Result<
        (
            TicketCategory,
            TicketPriority,
            Option<Asset>,
            Option<Department>,
        ),
        AppError,
    > {
        let category_fut = async {
            let category = self
                .category_repo
                .find_category_by_id(category_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error("category_id", "Kategori yang dipilih tidak valid.")
                })?;
            Ok(category)
        };

        let priority_fut = async {
            let priority = self
                .priority_repo
                .find_priority_by_id(priority_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error("priority_id", "Prioritas yang dipilih tidak valid.")
                })?;
            Ok(priority)
        };

        let asset_fut = async {
            let Some(id) = asset_id else {
                return Ok(None);
            };

            let asset = self.asset_repo.find_asset_by_id(id).await?.ok_or_else(|| {
                AppError::validation_error("asset_id", "Asset yang dipilih tidak valid.")
            })?;

            if matches!(asset.status, Retired | Lost) {
                return Err(AppError::validation_error(
                    "asset_id",
                    "Asset yang dipilih sudah tidak aktif.",
                ));
            }

            if !self
                .assignment_repo
                .is_asset_belongs_to_user(user_id, &id)
                .await?
            {
                return Err(AppError::validation_error(
                    "asset_id",
                    "Asset yang dipilih tidak sedang ter-assign kepada Anda.",
                ));
            }

            Ok(Some(asset))
        };

        let department_fut = async {
            let Some(id) = department_id else {
                return Ok(None);
            };

            Ok(self.department_repo.get_department_by_id(id).await.ok())
        };

        tokio::try_join!(category_fut, priority_fut, asset_fut, department_fut)
    }

    fn resolve_available_actions(&self, ticket: &Ticket, actor: &User) -> Vec<String> {
        let actors = resolve_ticket_actors(ticket, actor);

        let is_admin_or_manager =
            actors.contains(&TicketActor::Admin) || actors.contains(&TicketActor::Manager);
        let is_technician = actors.contains(&TicketActor::Technician)
            || actors.contains(&TicketActor::AnyTechnician);
        let is_reporter = actors.contains(&TicketActor::Reporter);

        let actions = if is_admin_or_manager {
            vec![
                "assign",
                "cancel",
                "change_priority",
                "comment",
                "attach",
                "edit",
            ]
        } else if is_technician {
            vec!["start"]
        } else if is_reporter {
            vec!["comment", "attach", "edit"]
        } else {
            vec![]
        };

        actions.into_iter().map(String::from).collect()
    }

    fn resolve_editable_fields(&self, ticket: &Ticket, user: &User) -> Vec<String> {
        if user.role_name.is_admin()
            || user.role_name.is_manager()
            || user.role_name.is_technician()
        {
            vec!["title".into(), "description".into(), "category_id".into()]
        } else if ticket.reporter_id == user.id {
            vec!["title".into(), "description".into()]
        } else {
            vec![]
        }
    }
}
