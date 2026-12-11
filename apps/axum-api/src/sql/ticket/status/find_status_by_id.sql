SELECT  
    id,
    name AS "name: TicketStatusName",
    description,
    is_closed,
    is_final,
    created_at,
    updated_at,
    deleted_at
FROM ticket_statuses WHERE id = $1 AND deleted_at IS NULL
