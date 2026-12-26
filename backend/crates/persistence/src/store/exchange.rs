//! Transactions for the first tradable item. The seller's proceeds stay in
//! escrow until collected. Never change another online character's wallet.
use super::*;
use crate::models::Progress;

#[derive(Debug, Clone, SurrealValue)]
pub struct Listing {
    pub offer_id: String,
    pub price: i64,
    pub seller: String,
    pub clan: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct Wallet {
    pub crystals: i64,
    pub potions: i64,
    pub clan: String,
    pub charm: bool,
    pub earned: i64,
    pub outcome: String,
}

#[derive(Debug, Clone, Default, SurrealValue)]
pub struct Order {
    pub nonce: String,
    pub kind: String,
    pub price: i64,
    pub offer: String,
    pub inviter: String,
    pub recipient: String,
    pub clan: String,
    pub now: i64,
}

impl Store {
    pub async fn wallet(&self, actor: &str) -> Result<Wallet, StoreError> {
        self.db.query("SELECT crystals ?? 0 AS crystals, potions ?? 0 AS potions, clan ?? '' AS clan, charm ?? false AS charm, earned ?? 0 AS earned, '' AS outcome FROM character WHERE character_id=$actor")
            .bind(("actor",actor.to_owned())).await.map_err(db_error)?.check().map_err(db_error)?
            .take::<Vec<Wallet>>(0).map_err(db_error)?.pop().ok_or(StoreError::NotFound)
    }

    pub async fn offers(
        &self,
        actor: &str,
        clan: &str,
        offset: u32,
    ) -> Result<Vec<Listing>, StoreError> {
        self.db.query("SELECT offer_id, price, seller, clan FROM potion_offer WHERE clan='' OR (clan=$clan AND recipient=$actor) OR seller=$actor ORDER BY price, offer_id LIMIT 10 START $offset")
            .bind(("actor",actor.to_owned())).bind(("clan",clan.to_owned())).bind(("offset",i64::from(offset)))
            .await.map_err(db_error)?.check().map_err(db_error)?.take(0).map_err(db_error)
    }

    pub async fn prices(&self, from: i64, now: i64) -> Result<Vec<i64>, StoreError> {
        self.db
            .query("SELECT VALUE price FROM potion_sale WHERE sold_at >= $from AND sold_at <= $now")
            .bind(("from", from))
            .bind(("now", now))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    /// A single statement atomically updates the actor, escrow and history.
    /// A replay returns the current wallet without applying stale state.
    pub async fn exchange(
        &self,
        actor: &str,
        state: Progress,
        op: Order,
        band: Option<(i64, i64)>,
    ) -> Result<Wallet, StoreError> {
        let (low, high) = band.unwrap_or((1, 0));
        self.db
            .query(include_str!("exchange.surql"))
            .bind(("actor", actor.to_owned()))
            .bind(("state", state))
            .bind(("op", op))
            .bind(("low", low))
            .bind(("high", high))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take::<Option<Wallet>>(0)
            .map_err(db_error)?
            .ok_or(StoreError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(kind: &str, nonce: &str) -> Order {
        Order {
            kind: kind.into(),
            nonce: nonce.into(),
            now: 1000,
            price: 10,
            offer: "public".into(),
            recipient: if kind == "trade" {
                "b".into()
            } else {
                String::new()
            },
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn escrow_retries_history_and_clan_limits() {
        let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
        store.apply_schema().await.unwrap();
        store.db.query("CREATE character SET character_id='a', account_id=1, normalized_name='anna'; CREATE character SET character_id='b',account_id=2, normalized_name='bella';").await.unwrap().check().unwrap();
        let mut state = Progress {
            level: 1,
            hp_percent: 100,
            mana_percent: 100,
            xp: 0,
            crystals: 30,
            potions: 2,
        };
        for _ in 0..2 {
            let listed = store
                .exchange("a", state.clone(), order("list", "public"), None)
                .await
                .unwrap();
            assert_eq!(listed.potions, 1);
        }
        let receipts: Vec<i64> = store
            .db
            .query("SELECT VALUE potions_delta FROM exchange_receipt WHERE actor='a'")
            .await
            .unwrap()
            .check()
            .unwrap()
            .take(0)
            .unwrap();
        assert_eq!(receipts, vec![-1]);
        assert_eq!(store.offers("b", "", 0).await.unwrap().len(), 1);
        let buyer = store
            .exchange("b", state.clone(), order("buy", "buy"), None)
            .await
            .unwrap();
        assert_eq!((buyer.crystals, buyer.potions), (20, 3));
        let replay = store
            .exchange("b", state.clone(), order("buy", "buy"), None)
            .await
            .unwrap();
        assert_eq!((replay.crystals, replay.potions), (20, 3));
        assert!(store.offers("b", "", 0).await.unwrap().is_empty());
        assert_eq!(store.prices(0, 1000).await.unwrap(), vec![10]);
        state.potions = 1;
        let paid = store
            .exchange("a", state.clone(), order("collect", "cash"), None)
            .await
            .unwrap();
        assert_eq!((paid.crystals, paid.earned), (40, 0));
        // Even after collection, an old listing must not roll the wallet back.
        let replay = store
            .exchange("a", state.clone(), order("list", "public"), None)
            .await
            .unwrap();
        assert_eq!((replay.crystals, replay.potions), (40, 1));
        assert!(store.offers("b", "", 0).await.unwrap().is_empty());
        state.crystals = 40;
        let band = Some((8, 12));
        let run = |kind: &str, id: &str| store.exchange("a", state.clone(), order(kind, id), band);
        assert_eq!(run("trade", "no_clan").await.unwrap().potions, 1);
        assert_eq!(run("found", "gold").await.unwrap().clan, "gold");
        assert_eq!(
            store
                .exchange("a", state.clone(), order("trade", "missing"), None)
                .await
                .unwrap()
                .potions,
            1
        );
        assert_eq!(run("trade", "outsider").await.unwrap().potions, 1);
        assert!(store.offers("b", "", 0).await.unwrap().is_empty());
        let other = Progress {
            potions: 3,
            crystals: 20,
            ..state.clone()
        };
        let buy = |id: &str, range| {
            store.exchange(
                "b",
                other.clone(),
                Order {
                    offer: "private".into(),
                    ..order("buy", id)
                },
                range,
            )
        };
        assert_eq!(buy("no", band).await.unwrap().potions, 3);
        let join = Order {
            clan: "gold".into(),
            inviter: "a".into(),
            ..order("join", "join")
        };
        assert_eq!(
            store
                .exchange("b", other.clone(), join, None)
                .await
                .unwrap()
                .clan,
            "gold"
        );
        assert_eq!(run("trade", "private").await.unwrap().potions, 0);
        assert_eq!(store.offers("b", "gold", 0).await.unwrap().len(), 1);
        store.db.query("CREATE character SET character_id='c',account_id=3,normalized_name='clara',clan='gold'").await.unwrap().check().unwrap();
        assert!(store.offers("c", "gold", 0).await.unwrap().is_empty());
        let intercept = Order {
            offer: "private".into(),
            ..order("buy", "intercept")
        };
        assert_eq!(
            store
                .exchange("c", other.clone(), intercept, band)
                .await
                .unwrap()
                .potions,
            3
        );
        assert_eq!(buy("changed", Some((12, 18))).await.unwrap().potions, 3);
        assert_eq!(buy("yes", band).await.unwrap().potions, 4);
        assert_eq!(store.prices(0, 1000).await.unwrap(), vec![10]);
        assert_eq!(store.wallet("a").await.unwrap().earned, 10);
    }
}
