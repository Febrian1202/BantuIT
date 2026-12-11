UPDATE tickets 
SET 
    status_id = $2,
    technician_id = $3,
    resolved_at = $4,
    closed_at = $5,
    updated_at = NOW()
WHERE id = $1 AND deleted_at IS NULL
RETURNING *;
