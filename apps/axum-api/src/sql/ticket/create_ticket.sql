INSERT INTO tickets (
    id,
    title,
    ticket_number,
    description,
    category_id,
    priority_id,
    status_id,
    reporter_id,
    department_id,
    asset_id,
    sla_duration_minutes,
    sla_deadline,
    created_at,
    updated_at
)
VALUES (
    $1,
    $2,
    $3,
    $4,
    $5,
    $6,
    $7,
    $8,
    $9,
    $10,
    $11,
    $12,
    $13,
    $13
)
RETURNING *;
