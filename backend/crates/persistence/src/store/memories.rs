use super::*;

impl Store {
    pub async fn create_ai_memory(&self, memory: &AiMemoryRecord) -> Result<(), StoreError> {
        self.db
            .query(
                "CREATE ai_memory SET memory_id = $memory_id, entity_id = $entity_id, \
                 content = $content, importance = $importance, tags = $tags, created_at = $created_at",
            )
            .bind(("memory_id", memory.memory_id.clone()))
            .bind(("entity_id", memory.entity_id.clone()))
            .bind(("content", memory.content.clone()))
            .bind(("importance", memory.importance))
            .bind(("tags", memory.tags.clone()))
            .bind(("created_at", memory.created_at.clone()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn list_ai_memories(
        &self,
        entity_id: Option<&str>,
        limit: i64,
    ) -> Result<Vec<AiMemoryRecord>, StoreError> {
        let sql = format!("SELECT {MEMORY_COLUMNS} FROM ai_memory");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AiMemoryRecord> = response.take(0).map_err(db_error)?;
        if let Some(entity_id) = entity_id {
            rows.retain(|row| row.entity_id == entity_id);
        }
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        rows.truncate(limit.clamp(1, 200) as usize);
        Ok(rows)
    }
}
