pub mod ticket_attachment_repository;
pub mod ticket_category_repository;
pub mod ticket_comment_repository;
pub mod ticket_history_repository;
pub mod ticket_priority_repository;
pub mod ticket_repository;
pub mod ticket_status_repository;

pub use ticket_attachment_repository::TicketAttachmentRepository;
pub use ticket_category_repository::TicketCategoryRepository;
pub use ticket_comment_repository::TicketCommentRepository;
pub use ticket_history_repository::TicketHistoryRepository;
pub use ticket_priority_repository::TicketPriorityRepository;
pub use ticket_repository::TicketRepository;
pub use ticket_status_repository::TicketStatusRepository;
