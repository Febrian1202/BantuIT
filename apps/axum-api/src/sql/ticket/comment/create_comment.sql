INSERT INTO ticket_comments (ticket_id, user_id, body, created_at, updated_at) 
VALUES ( $1, $2, $3, NOW(), NOW())
RETURNING *;
