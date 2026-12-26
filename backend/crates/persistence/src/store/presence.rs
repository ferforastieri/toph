use super::*;

impl Store {
    /// Conditional write on the character itself serializes competing processes.
    /// All deadlines use the database clock. The token never reaches a client.
    pub async fn claim_character(
        &self,
        account: i64,
        actor: &str,
        lease: &str,
        worker: &str,
    ) -> Result<bool, StoreError> {
        if lease.is_empty() || worker.is_empty() {
            return Ok(false);
        }
        let rows:Vec<String> = self.db.query("UPDATE character SET game_sequence=-1, game_lease=$lease, game_worker=$worker, game_until=time::now()+15s
          WHERE character_id=$actor AND account_id=$account AND deletion_scheduled_at IS NONE
          AND (game_lease IS NONE OR game_until <= time::now()) RETURN VALUE character_id")
          .bind(("actor",actor.to_owned())).bind(("account",account)).bind(("lease",lease.to_owned())).bind(("worker",worker.to_owned()))
          .await.map_err(db_error)?.check().map_err(db_error)?.take(0).map_err(db_error)?;
        Ok(rows.len() == 1)
    }

    /// Only called during recovery with exclusive ownership of the previous worker journal.
    pub async fn release_worker(&self, worker: &str) -> Result<(), StoreError> {
        self.db.query("UPDATE character SET game_lease=NONE, game_worker=NONE, game_until=NONE WHERE game_worker=$worker")
            .bind(("worker",worker.to_owned())).await.map_err(db_error)?.check().map_err(db_error)?;
        Ok(())
    }

    pub async fn release_character(&self, actor: &str, lease: &str) -> Result<(), StoreError> {
        self.db.query("UPDATE character SET game_lease=NONE, game_worker=NONE, game_until=NONE WHERE character_id=$actor AND game_lease=$lease")
            .bind(("actor",actor.to_owned())).bind(("lease",lease.to_owned())).await.map_err(db_error)?.check().map_err(db_error)?;
        Ok(())
    }
}
