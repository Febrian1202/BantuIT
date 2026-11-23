INSERT INTO ticket_histories (user_id, ticket_id, field_change, old_value, new_value, created_at)
VALUES ($1, $2, $3, $4, $5, NOW())
RETURNING *
