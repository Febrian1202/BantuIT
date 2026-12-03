UPDATE tickets
SET 
title = $2,
description = $3,
category_id = $4,
updated_at = NOW()
WHERE id = $1 AND deleted_at IS NULL
RETURNING *;
