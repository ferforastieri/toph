use super::*;

impl Store {
    pub async fn balances(&self) -> Result<Vec<crate::models::BalanceRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM balance")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn save_balance(
        &self,
        record: crate::models::BalanceRecord,
        audit: AuditRecord,
    ) -> Result<bool, StoreError> {
        self.db
            .query(
                "RETURN {
          LET $previous = (SELECT VALUE revision FROM balance WHERE archetype = $change.archetype);
          IF ($previous[0] ?? 0) != $change.revision - 1 { RETURN false; };
          UPSERT balance CONTENT $change WHERE archetype = $change.archetype;
          CREATE audit CONTENT $audit;
          RETURN true;
        };",
            )
            .bind(("change", record))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take::<Option<bool>>(0)
            .map_err(db_error)?
            .ok_or_else(|| StoreError::Database("missing balance result".into()))
    }
}
