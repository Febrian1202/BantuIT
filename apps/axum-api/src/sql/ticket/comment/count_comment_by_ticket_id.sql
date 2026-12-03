SELECT COUNT(*) AS "count!" FROM ticket_comments WHERE ticket_id = $1 AND deleted_at IS NULL;
