pub mod models;
pub mod store;

pub use models::{
    AccountRecord, AiMemoryRecord, AuditRecord, CharacterCreateOutcome, CharacterIdRow,
    CharacterPositionRecord, CharacterRecord, MaintenanceRecord, NewsRecord, SessionRecord,
    WorldSnapshotRecord,
};
pub use store::{Store, StoreError, SurrealConfig};

#[cfg(test)]
mod tests {
    use super::*;
    use toph_domain::{Account, AccountRole, AccountStatus, Character};

    async fn store() -> Store {
        let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
        store.apply_schema().await.unwrap();
        store
    }

    fn account(name: &str) -> Account {
        Account::new(1001, name, "hash".into(), "2026-01-01T00:00:00Z".into())
    }

    #[tokio::test]
    async fn account_roundtrip_and_lifecycle() {
        let store = store().await;
        let account = account("Toph");
        assert!(store.create_account(&account).await.unwrap());
        assert!(
            !store
                .create_account(&account_with_id("TOPH", 1002))
                .await
                .unwrap()
        );

        let found = store
            .find_account_by_normalized_name("TOPH")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(found.user_name, "Toph");
        assert!(found.is_active());

        let promoted = store
            .set_account_role(1001, AccountRole::Administrator)
            .await
            .unwrap()
            .unwrap();
        assert!(promoted.is_admin());

        let suspended = store
            .update_account_status(
                1001,
                AccountStatus::Suspended,
                Some("teste"),
                Some("2026-01-02T00:00:00Z"),
            )
            .await
            .unwrap()
            .unwrap();
        assert!(!suspended.is_active());
        assert_eq!(suspended.suspension_reason.as_deref(), Some("teste"));
        assert_eq!(store.count_accounts().await.unwrap(), 1);
    }

    fn account_with_id(name: &str, id: i64) -> Account {
        let mut value = account(name);
        value.account_id = id;
        value
    }

    #[tokio::test]
    async fn characters_respect_rules_and_deletion_grace() {
        let store = store().await;
        store.create_account(&account("Toph")).await.unwrap();

        let first = Character::new(
            "char-1".into(),
            1001,
            "Asta",
            "warrior",
            "female",
            "2026-01-01T00:00:00Z".into(),
        );
        assert!(matches!(
            store.create_character(&first).await.unwrap(),
            CharacterCreateOutcome::Created
        ));
        let duplicate = Character::new(
            "char-2".into(),
            1001,
            "Asta",
            "wizard",
            "male",
            "2026-01-01T00:01:00Z".into(),
        );
        assert!(matches!(
            store.create_character(&duplicate).await.unwrap(),
            CharacterCreateOutcome::NameUnavailable
        ));

        let scheduled = store
            .schedule_character_deletion(1001, "char-1", "2026-01-08T00:00:00Z")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            scheduled.deletion_scheduled_at.as_deref(),
            Some("2026-01-08T00:00:00Z")
        );
        assert_eq!(
            store
                .delete_expired_characters("2026-01-07T23:59:59Z")
                .await
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .delete_expired_characters("2026-01-08T00:00:00Z")
                .await
                .unwrap(),
            1
        );
        assert!(
            store
                .list_characters_by_account(1001)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn sessions_tickets_and_snapshots_persist() {
        let store = store().await;
        store
            .store_session(
                "hash-a",
                1001,
                "access",
                "2026-01-01T01:00:00Z",
                "2026-01-01T00:00:00Z",
            )
            .await
            .unwrap();
        let session = store
            .find_session("hash-a", "access")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(session.account_id, 1001);
        store.delete_session("hash-a", "access").await.unwrap();
        assert!(
            store
                .find_session("hash-a", "access")
                .await
                .unwrap()
                .is_none()
        );

        assert!(
            store
                .consume_ticket("ticket-1", "2026-01-01T00:02:00Z", "2026-01-01T00:00:00Z")
                .await
                .unwrap()
        );
        assert!(
            !store
                .consume_ticket("ticket-1", "2026-01-01T00:02:00Z", "2026-01-01T00:00:00Z")
                .await
                .unwrap()
        );

        store
            .set_maintenance("alpha", true, Some("manutenção"), "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        let maintenance = store.get_maintenance("alpha").await.unwrap().unwrap();
        assert!(maintenance.enabled);

        store
            .save_world_snapshot("verdalva", 42, r#"[{"x":1}]"#, "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        store
            .save_world_snapshot("verdalva", 43, r#"[{"x":2}]"#, "2026-01-01T00:00:01Z")
            .await
            .unwrap();
        assert_eq!(
            store
                .load_world_snapshot("verdalva")
                .await
                .unwrap()
                .unwrap()
                .tick,
            43
        );

        store
            .save_character_position("char-1", "verdalva", 1.5, -2.0, "2026-01-01T00:00:00Z")
            .await
            .unwrap();
        store
            .save_character_position("char-1", "verdalva", 3.0, 4.0, "2026-01-01T00:00:01Z")
            .await
            .unwrap();
        let position = store
            .load_character_position("char-1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!((position.x, position.y), (3.0, 4.0));
    }

    #[tokio::test]
    async fn failed_audit_rolls_back_news_changes() {
        let store = store().await;
        let audit = AuditRecord {
            audit_id: 10,
            administrator_account_id: 1,
            action: "news.publish".into(),
            target: "test".into(),
            details: String::new(),
            created_at: "2026-12-21T00:00:00Z".into(),
        };
        store.append_audit(&audit).await.unwrap();
        let article = NewsRecord {
            news_id: "test".into(),
            title: "Título".into(),
            category: "Aviso".into(),
            published_at: audit.created_at.clone(),
            scene: "solmar".into(),
            body: "Texto".into(),
            locale: "pt".into(),
        };
        // The duplicate audit ID makes the second write fail.
        assert!(
            store
                .publish_news(article.clone(), audit.clone())
                .await
                .is_err()
        );
        assert!(store.list_news("pt".into(), 0, 3).await.unwrap().is_empty());

        store
            .publish_news(
                article.clone(),
                AuditRecord {
                    audit_id: 11,
                    ..audit.clone()
                },
            )
            .await
            .unwrap();
        let edited = NewsRecord {
            title: "Novo título".into(),
            ..article
        };
        for replacement in [Some(edited), None] {
            assert!(
                store
                    .change_news("test".into(), replacement, audit.clone())
                    .await
                    .is_err()
            );
            let feed = store.list_news("pt".into(), 0, 3).await.unwrap();
            assert_eq!(feed.len(), 1);
            assert_eq!(feed[0].title, "Título");
        }
    }

    #[tokio::test]
    async fn ai_memories_and_audit_are_stored() {
        let store = store().await;
        store
            .create_ai_memory(&AiMemoryRecord {
                memory_id: "mem-1".into(),
                entity_id: "npc-1".into(),
                content: "O jogador ajudou na clareira.".into(),
                importance: 0.9,
                tags: vec!["clareira".into()],
                created_at: "2026-01-01T00:00:00Z".into(),
            })
            .await
            .unwrap();
        let memories = store.list_ai_memories(Some("npc-1"), 10).await.unwrap();
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].content, "O jogador ajudou na clareira.");

        store
            .append_audit(&AuditRecord {
                audit_id: 1,
                administrator_account_id: 1001,
                action: "account.suspend".into(),
                target: "1002".into(),
                details: "motivo".into(),
                created_at: "2026-01-01T00:00:00Z".into(),
            })
            .await
            .unwrap();
        assert_eq!(store.list_audit(10).await.unwrap().len(), 1);
    }
}
