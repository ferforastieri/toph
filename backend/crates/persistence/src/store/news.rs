use super::*;

impl Store {
    pub async fn list_news(
        &self,
        locale: String,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<NewsRecord>, StoreError> {
        self.db
            .query(
                "SELECT * OMIT id FROM news WHERE locale = $locale
            ORDER BY published_at DESC, news_id DESC LIMIT $take START $offset",
            )
            .bind(("locale", locale))
            .bind(("take", limit))
            .bind(("offset", offset))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    // The audit entry and the publication must commit together.
    pub async fn publish_news(
        &self,
        article: NewsRecord,
        audit: AuditRecord,
    ) -> Result<(), StoreError> {
        self.db
            .query(
                "BEGIN TRANSACTION;
            CREATE news CONTENT $article;
            CREATE audit CONTENT $audit;
            COMMIT TRANSACTION;",
            )
            .bind(("article", article))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn change_news(
        &self,
        id: String,
        replacement: Option<NewsRecord>,
        audit: AuditRecord,
    ) -> Result<bool, StoreError> {
        // Edits keep the original publication date and position in the feed.
        let change = if replacement.is_some() {
            "UPDATE news SET title = $article.title, body = $article.body,
             category = $article.category, scene = $article.scene, locale = $article.locale
             WHERE news_id = $news_id RETURN AFTER"
        } else {
            "DELETE news WHERE news_id = $news_id RETURN BEFORE"
        };
        // A single statement is transactional and returns just the block's result.
        let sql = format!(
            "RETURN {{
                LET $changed = ({change});
                IF array::len($changed) > 0 {{ CREATE audit CONTENT $audit; }};
                RETURN array::len($changed) > 0;
            }};"
        );
        self.db
            .query(sql)
            .bind(("news_id", id))
            .bind(("article", replacement))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take::<Option<bool>>(0)
            .map_err(db_error)?
            .ok_or_else(|| StoreError::Database("missing news mutation result".into()))
    }

    // ---- AI memory & audit ----
}
