use std::{sync::Arc, time::Instant};

use sqlx::PgPool;

use crate::{
    application::services::{
        admin::DepartmentService,
        audit::AuditLogger,
        auth::{AuthService, ProfileService},
        notification::notification_service::NotificationService,
        ticket::{
            TicketCategoryService, TicketPriorityService, TicketService,
            ticket_service::TicketRepo, ticket_status_service::TicketStatusService,
        },
    },
    infrastructure::{
        AppConfig,
        repositories::{
            asset::{AssetAssignmentRepository, AssetRepository},
            audit::AuditLogRepository,
            auth::{AuthRepository, ProfileRepository},
            department::DepartmentRepository,
            notification::NotificationRepository,
            ticket::{
                TicketAttachmentRepository, TicketCategoryRepository, TicketCommentRepository,
                TicketHistoryRepository, TicketPriorityRepository, TicketRepository,
                TicketStatusRepository,
            },
            user::UserRepository,
        },
    },
    interface::middleware::rate_limiter::RateLimiterRegistry,
};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub pool: PgPool,
    pub started_at: Instant,
    pub ticket_service: TicketService,
    pub auth_service: AuthService,
    pub profile_service: ProfileService,
    pub ticket_category_service: TicketCategoryService,
    pub ticket_priority_service: TicketPriorityService,
    pub department_service: DepartmentService,
    pub status_service: TicketStatusService,
    pub rate_limit: RateLimiterRegistry,
}

impl AppState {
    pub fn new(config: AppConfig, pool: PgPool, started_at: Instant) -> Self {
        // Setup AuditLogRepo
        let pg_audit_log_repo = AuditLogRepository::new(pool.clone());
        let audit_log_repo = Arc::new(pg_audit_log_repo);
        let audit_logger = AuditLogger::new(audit_log_repo);

        // Setup DepartmentRepo
        let pg_department_repo = DepartmentRepository::new(pool.clone());
        let department_repo = Arc::new(pg_department_repo);
        let department_service =
            DepartmentService::new(pool.clone(), department_repo.clone(), audit_logger.clone());

        // Setup UserRepo
        let pg_user_repo = UserRepository::new(pool.clone());
        let user_repo = Arc::new(pg_user_repo);

        // Setup AssetRepo
        let pg_asset_repo = AssetRepository::new(pool.clone());
        let asset_repo = Arc::new(pg_asset_repo);

        // Setup AssetAssignmentRepo
        let pg_assignment_repo = AssetAssignmentRepository::new(pool.clone());
        let assignment_repo = Arc::new(pg_assignment_repo);

        // Setup AttachmentRepo
        let pg_attachment_repo = TicketAttachmentRepository::new(pool.clone());
        let attachment_repo = Arc::new(pg_attachment_repo);

        // Setup CommentRepo
        let pg_comment_repo = TicketCommentRepository::new(pool.clone());
        let comment_repo = Arc::new(pg_comment_repo);

        // Setup TicketPriorityRepo
        let pg_priority_repo = TicketPriorityRepository::new(pool.clone());
        let priority_repo = Arc::new(pg_priority_repo);
        let ticket_priority_service =
            TicketPriorityService::new(pool.clone(), priority_repo.clone(), audit_logger.clone());

        // Setup NotificationRepo
        let pg_notif_repo = NotificationRepository::new(pool.clone());
        let notif_repo = Arc::new(pg_notif_repo);
        let notif_service = NotificationService::new(notif_repo);

        // Setup StatusRepo
        let pg_status_repo = TicketStatusRepository::new(pool.clone());
        let status_repo = Arc::new(pg_status_repo);

        // Setup HistoryRepo
        let pg_history_repo = TicketHistoryRepository::new(pool.clone());
        let history_repo = Arc::new(pg_history_repo);

        // Setup AuthRepo dan AuthService
        let pg_auth_repo = AuthRepository::new(pool.clone());
        let auth_repo = Arc::new(pg_auth_repo);
        let auth_service = AuthService::new(auth_repo.clone(), department_repo.clone());

        // Setup ProfileRepo dan ProfileService
        let pg_profile_repo = ProfileRepository::new(pool.clone());
        let profile_repo = Arc::new(pg_profile_repo);
        let profile_service = ProfileService::new(profile_repo, auth_repo, department_repo.clone());

        // Setup TicketCategoryRepo dan TicketCategoryService
        let pg_category_repo = TicketCategoryRepository::new(pool.clone());
        let category_repo = Arc::new(pg_category_repo);
        let ticket_category_service =
            TicketCategoryService::new(pool.clone(), category_repo.clone(), audit_logger.clone());

        // Setup TicketRepo dan TicketService
        let pg_ticket_repo = TicketRepository::new(pool.clone());
        let ticket_repo = Arc::new(pg_ticket_repo);
        let ticket_service = TicketService::new(
            TicketRepo::new(
                ticket_repo.clone(),
                category_repo,
                priority_repo,
                attachment_repo,
                comment_repo.clone(),
                history_repo.clone(),
            ),
            asset_repo,
            assignment_repo,
            // status_repo,
            user_repo.clone(),
            department_repo,
            audit_logger.clone(),
            pool.clone(),
        );

        // Setup TicketStatusService
        let status_service = TicketStatusService::new(
            pool.clone(),
            status_repo,
            ticket_repo,
            history_repo,
            comment_repo,
            user_repo,
            ticket_service.clone(),
            notif_service,
            audit_logger,
        );

        // Setup rate-limit
        let rate_limit = RateLimiterRegistry::new(config.env.clone());

        Self {
            config,
            pool,
            started_at,
            ticket_service,
            auth_service,
            profile_service,
            rate_limit,
            ticket_category_service,
            ticket_priority_service,
            status_service,
            department_service,
        }
    }
}
