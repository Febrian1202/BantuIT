SELECT EXISTS(
    SELECT 1 FROM ticket_priorities
    WHERE id = $1 AND deleted_at IS NULL
) AS "exists!";
