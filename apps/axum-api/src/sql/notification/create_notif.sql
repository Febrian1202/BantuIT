INSERT INTO notifications (
    id,
    user_id, type, data, created_at
) VALUES ( $1, $2, $3, $4, NOW() )
RETURNING 
    id,
    user_id,
    type AS "type: NotificationType",
    read_at,
    data,
    is_read,
    created_at;

