use super::*;

impl Store {
    pub async fn append_audit(&self, audit: &AuditRecord) -> Result<(), StoreError> {
        self.db
            .query(
                "CREATE audit SET audit_id = $audit_id, \
                 administrator_account_id = $administrator_account_id, action = $action, \
                 target = $target, details = $details, created_at = $created_at",
            )
            .bind(("audit_id", audit.audit_id))
            .bind(("administrator_account_id", audit.administrator_account_id))
            .bind(("action", audit.action.clone()))
            .bind(("target", audit.target.clone()))
            .bind(("details", audit.details.clone()))
            .bind(("created_at", audit.created_at.clone()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn list_audit(&self, take: i64) -> Result<Vec<AuditRecord>, StoreError> {
        let sql = format!("SELECT {AUDIT_COLUMNS} FROM audit");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AuditRecord> = response.take(0).map_err(db_error)?;
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        rows.truncate(take.clamp(1, 200) as usize);
        Ok(rows)
    }
}
