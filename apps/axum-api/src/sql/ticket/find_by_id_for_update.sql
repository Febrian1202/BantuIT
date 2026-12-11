SELECT *
FROM tickets 
WHERE id = $1 AND deleted_at IS NULL
FOR UPDATE;
