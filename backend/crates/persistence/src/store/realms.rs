use super::*;

impl Store {
    pub async fn create_realm(
        &self,
        realm: crate::models::RealmRecord,
        audit: AuditRecord,
    ) -> Result<(), StoreError> {
        self.db.query("BEGIN TRANSACTION; CREATE realm CONTENT $realm; CREATE audit CONTENT $audit; COMMIT TRANSACTION;")
            .bind(("realm", realm)).bind(("audit", audit))
            .await.map_err(db_error)?.check().map_err(db_error)?;
        Ok(())
    }

    pub async fn realms(&self) -> Result<Vec<crate::models::RealmRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM realm ORDER BY name")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn maintenance_states(&self) -> Result<Vec<MaintenanceRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM server_state")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn get_maintenance(
        &self,
        server_id: &str,
    ) -> Result<Option<MaintenanceRecord>, StoreError> {
        let mut response = self
            .db
            .query(
                "SELECT server_id, enabled, message, updated_at FROM server_state \
                 WHERE server_id = $server_id LIMIT 1",
            )
            .bind(("server_id", server_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<MaintenanceRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn set_maintenance(
        &self,
        server_id: &str,
        enabled: bool,
        message: Option<&str>,
        updated_at: &str,
    ) -> Result<MaintenanceRecord, StoreError> {
        let existing = self.get_maintenance(server_id).await?;
        if existing.is_some() {
            self.db
                .query(
                    "UPDATE server_state SET enabled = $enabled, message = $message, \
                     updated_at = $updated_at WHERE server_id = $server_id",
                )
                .bind(("enabled", enabled))
                .bind(("message", message.map(str::to_string)))
                .bind(("updated_at", updated_at.to_string()))
                .bind(("server_id", server_id.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        } else {
            self.db
                .query(
                    "CREATE server_state SET server_id = $server_id, enabled = $enabled, \
                     message = $message, updated_at = $updated_at",
                )
                .bind(("server_id", server_id.to_string()))
                .bind(("enabled", enabled))
                .bind(("message", message.map(str::to_string)))
                .bind(("updated_at", updated_at.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        self.get_maintenance(server_id)
            .await?
            .ok_or(StoreError::NotFound)
    }
}
