use super::*;

impl Store {
    pub async fn create_account(&self, account: &Account) -> Result<bool, StoreError> {
        if self
            .find_account_by_normalized_name(&account.normalized_user_name)
            .await?
            .is_some()
        {
            return Ok(false);
        }
        let response = self
            .db
            .query(
                "CREATE account SET account_id = $account_id, user_name = $user_name, \
                 normalized_user_name = $normalized_user_name, password_hash = $password_hash, \
                 role = $role, status = $status, suspension_reason = $suspension_reason, \
                 suspended_at = $suspended_at, created_at = $created_at",
            )
            .bind(("account_id", account.account_id))
            .bind(("user_name", account.user_name.clone()))
            .bind(("normalized_user_name", account.normalized_user_name.clone()))
            .bind(("password_hash", account.password_hash.clone()))
            .bind(("role", account.role.as_str().to_string()))
            .bind(("status", account.status.as_str().to_string()))
            .bind(("suspension_reason", account.suspension_reason.clone()))
            .bind(("suspended_at", account.suspended_at.clone()))
            .bind(("created_at", account.created_at.clone()))
            .await
            .map_err(db_error)?;
        match response.check() {
            Ok(_) => Ok(true),
            Err(error) if is_unique_violation(&error.to_string()) => Ok(false),
            Err(error) => Err(db_error(error)),
        }
    }

    pub async fn find_account_by_normalized_name(
        &self,
        normalized_user_name: &str,
    ) -> Result<Option<AccountRecord>, StoreError> {
        let sql = format!(
            "SELECT {ACCOUNT_COLUMNS} FROM account WHERE normalized_user_name = $name LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("name", normalized_user_name.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn find_account_by_id(
        &self,
        account_id: i64,
    ) -> Result<Option<AccountRecord>, StoreError> {
        let sql = format!("SELECT {ACCOUNT_COLUMNS} FROM account WHERE account_id = $id LIMIT 1");
        let mut response = self
            .db
            .query(sql)
            .bind(("id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn list_accounts(&self) -> Result<Vec<AccountRecord>, StoreError> {
        let sql = format!("SELECT {ACCOUNT_COLUMNS} FROM account");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(rows)
    }

    pub async fn count_accounts(&self) -> Result<i64, StoreError> {
        let mut response = self
            .db
            .query("SELECT account_id FROM account")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let rows: Vec<AccountIdRow> = response.take(0).map_err(db_error)?;
        Ok(rows.len() as i64)
    }

    pub async fn update_account_status(
        &self,
        account_id: i64,
        status: AccountStatus,
        reason: Option<&str>,
        suspended_at: Option<&str>,
    ) -> Result<Option<AccountRecord>, StoreError> {
        self.db
            .query(
                "UPDATE account SET status = $status, suspension_reason = $reason, \
                 suspended_at = $suspended_at WHERE account_id = $account_id",
            )
            .bind(("status", status.as_str().to_string()))
            .bind(("reason", reason.map(str::to_string)))
            .bind(("suspended_at", suspended_at.map(str::to_string)))
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_account_by_id(account_id).await
    }

    pub async fn set_account_role(
        &self,
        account_id: i64,
        role: AccountRole,
    ) -> Result<Option<AccountRecord>, StoreError> {
        self.db
            .query("UPDATE account SET role = $role WHERE account_id = $account_id")
            .bind(("role", role.as_str().to_string()))
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_account_by_id(account_id).await
    }

    // ---- Characters ----
}
