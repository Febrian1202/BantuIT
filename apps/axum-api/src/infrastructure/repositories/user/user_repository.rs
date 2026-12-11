use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::{
        enums::{RoleName, UserStatus},
        models::User,
        repositories::user::UserRepo,
    },
};

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepo for UserRepository {
    async fn get_user_by_id(&self, id: Uuid) -> Result<User, AppError> {
        let user = sqlx::query_file_as!(User, "./src/sql/user/get_user_by_id.sql", id)
            .fetch_one(&self.pool)
            .await?;

        Ok(user)
    }

    async fn get_active_manager(&self) -> Result<Vec<User>, AppError> {
        let managers = sqlx::query_file_as!(User, "./src/sql/user/get_active_managers.sql")
            .fetch_all(&self.pool)
            .await?;

        Ok(managers)
    }
}
