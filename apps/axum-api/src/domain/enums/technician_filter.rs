use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum TechnicianFilter {
    Unassigned,
    Id(Uuid),
}
