use chrono::{DateTime, Duration, Utc};

pub struct SlaService;

impl SlaService {
    /// Menghitung deadline berdasarkan waktu pembuatan dan durasi dalam menit.
    pub fn calculate_deadline(created_at: DateTime<Utc>, duration_minutes: i32) -> DateTime<Utc> {
        created_at + Duration::minutes(duration_minutes as i64)
    }

    /// Memeriksa apakah tiket terbreached (terlambat).
    pub fn is_breached(
        sla_breached: bool,
        sla_deadline: Option<DateTime<Utc>>,
        is_closed: bool,
        now: DateTime<Utc>,
    ) -> bool {
        if sla_breached {
            return true;
        }

        let Some(deadline) = sla_deadline else {
            return false;
        };

        if is_closed {
            return false;
        }

        now > deadline
    }

    /// Menghitung jumlah menit yang tersisa sebelum tiket terbreached (terlambat).
    pub fn remaining_minutes(
        sla_deadline: Option<DateTime<Utc>>,
        resolved_at: Option<DateTime<Utc>>,
        closed_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Option<i64> {
        if resolved_at.is_some() || closed_at.is_some() {
            return None;
        }

        let deadline = sla_deadline?;
        Some((deadline - now).num_minutes())
    }

    /// Lable string untuk response API
    pub fn resolve_sla_status(
        sla_breached: bool,
        sla_deadline: Option<DateTime<Utc>>,
        is_closed: bool,
        now: DateTime<Utc>,
    ) -> &'static str {
        if Self::is_breached(sla_breached, sla_deadline, is_closed, now) {
            "breached"
        } else {
            "on_track"
        }
    }
}
