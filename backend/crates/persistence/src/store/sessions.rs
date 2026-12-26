use super::*;

impl Store {
    pub async fn store_session(
        &self,
        token_hash: &str,
        account_id: i64,
        kind: &str,
        expires_at: &str,
        created_at: &str,
    ) -> Result<(), StoreError> {
        self.db
            .query("DELETE session WHERE token_hash = $token_hash")
            .bind(("token_hash", token_hash.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.db
            .query(
                "CREATE session SET token_hash = $token_hash, account_id = $account_id, \
                 kind = $kind, expires_at = $expires_at, created_at = $created_at",
            )
            .bind(("token_hash", token_hash.to_string()))
            .bind(("account_id", account_id))
            .bind(("kind", kind.to_string()))
            .bind(("expires_at", expires_at.to_string()))
            .bind(("created_at", created_at.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn find_session(
        &self,
        token_hash: &str,
        kind: &str,
    ) -> Result<Option<SessionRecord>, StoreError> {
        let sql = format!(
            "SELECT {SESSION_COLUMNS} FROM session WHERE token_hash = $token_hash AND kind = $kind LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("token_hash", token_hash.to_string()))
            .bind(("kind", kind.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<SessionRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn delete_session(
        &self,
        token_hash: &str,
        kind: &str,
    ) -> Result<Option<SessionRecord>, StoreError> {
        let existing = self.find_session(token_hash, kind).await?;
        if existing.is_some() {
            self.db
                .query("DELETE session WHERE token_hash = $token_hash AND kind = $kind")
                .bind(("token_hash", token_hash.to_string()))
                .bind(("kind", kind.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        Ok(existing)
    }

    pub async fn delete_sessions_for_account(&self, account_id: i64) -> Result<(), StoreError> {
        self.db
            .query("DELETE session WHERE account_id = $account_id")
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn consume_ticket(
        &self,
        jti: &str,
        expires_at: &str,
        now: &str,
    ) -> Result<bool, StoreError> {
        self.db
            .query("DELETE ticket_use WHERE expires_at <= $now")
            .bind(("now", now.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut response = self
            .db
            .query("SELECT jti FROM ticket_use WHERE jti = $jti LIMIT 1")
            .bind(("jti", jti.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        #[derive(Debug, SurrealValue)]
        struct JtiRow {
            jti: String,
        }
        let rows: Vec<JtiRow> = response.take(0).map_err(db_error)?;
        if !rows.is_empty() {
            return Ok(false);
        }
        let response = self
            .db
            .query("CREATE ticket_use SET jti = $jti, expires_at = $expires_at")
            .bind(("jti", jti.to_string()))
            .bind(("expires_at", expires_at.to_string()))
            .await
            .map_err(db_error)?;
        match response.check() {
            Ok(_) => Ok(true),
            Err(error) if is_unique_violation(&error.to_string()) => Ok(false),
            Err(error) => Err(db_error(error)),
        }
    }

    // ---- Servers, snapshots and positions ----
}
