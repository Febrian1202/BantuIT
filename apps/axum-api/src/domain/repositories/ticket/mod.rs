pub mod ticket_category_repo;
pub mod ticket_history_repo;
pub mod ticket_priority_repo;
pub mod ticket_repo;
pub mod ticket_status_repo;

pub use ticket_category_repo::{DynTicketCategoryRepo, TicketCategoryRepo};
pub use ticket_history_repo::{DynTicketHistoryRepo, TicketHistoryRepo};
pub use ticket_priority_repo::{DynTicketPriorityRepo, TicketPriorityRepo};
pub use ticket_repo::{DynTicketRepo, TicketRepo};
pub use ticket_status_repo::{DynTicketStatusRepo, TicketStatusRepo};
