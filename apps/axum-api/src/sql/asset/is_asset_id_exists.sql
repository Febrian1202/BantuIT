SELECT EXISTS (
    SELECT 1 FROM assets WHERE id = $1 AND deleted_at IS NULL
) AS "is_exists!";
