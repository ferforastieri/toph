RETURN {
    LET $me = (SELECT * FROM character WHERE character_id=$actor)[0];
    IF $me = NONE OR $op.lease = '' OR $me.game_lease != $op.lease { RETURN NONE; };
    LET $receipt = (SELECT VALUE operation FROM exchange_receipt WHERE operation=$op.nonce LIMIT 1)[0];
    IF $me.last_op != $op.nonce AND $receipt = NONE {
        IF $me.game_sequence >= $op.sequence OR $me.game_until <= time::now() { RETURN NONE; };
        UPDATE $me.id SET game_sequence=$op.sequence;
        LET $clan = $me.clan ?? '';
        LET $earned = $me.earned ?? 0;
        LET $charm = $me.charm ?? false;
        LET $offer = (SELECT * FROM potion_offer WHERE offer_id=$op.offer)[0];
        LET $seller = (SELECT * FROM character WHERE character_id=$offer.seller)[0];
        -- A quote obtained before checkout may already be stale on another node.
        LET $direct = $op.kind='trade' OR ($op.kind='buy' AND $offer!=NONE AND $offer.clan!='');
        IF $direct OR ($op.kind='buy' AND $offer!=NONE) {
            -- Establish a shared write conflict for trades and public sales.
            UPSERT market_clock:potion SET revision=(revision ?? 0)+1;
        };
        LET $recent = IF $direct { SELECT VALUE price FROM potion_sale WHERE sold_at >= $op.now - 604800 AND sold_at <= $op.now AND price>0 } ELSE { [] };
        LET $median = IF array::len($recent)>0 { math::median($recent) } ELSE { 0 };
        LET $amount = IF $op.kind='buy' { $offer.price ?? 0 } ELSE { $op.price };
        LET $fair = $median>0 AND $amount*5 >= $median*4 AND $amount*5 <= $median*6;
        UPDATE $me.id MERGE $state; UPDATE $me.id SET last_op=$op.nonce, outcome='Operação recusada';
        IF $op.kind='found' AND $clan='' {
            UPDATE $me.id SET clan=$op.nonce, outcome='Clã criado';
        } ELSE IF $op.kind='join' AND $clan='' AND $op.clan!='' {
            LET $member = (SELECT VALUE clan FROM character WHERE character_id=$op.inviter)[0];
            IF $member=$op.clan {
                UPDATE $me.id SET clan=$member, outcome='Você entrou no clã';
            };
        } ELSE IF $op.kind='leave' AND $clan!='' {
            UPDATE $me.id SET clan='', outcome='Você saiu do clã';
        } ELSE IF $op.kind='charm' {
            UPDATE $me.id SET charm=!$charm, outcome='Equipamento atualizado';
        } ELSE IF $op.kind='collect' AND $earned>0 {
            UPDATE $me.id SET crystals+=$earned, earned=0, outcome='Vendas recebidas';
        } ELSE IF $op.kind='list' OR $op.kind='trade' {
            LET $private = $op.kind='trade';
            LET $recipient = (SELECT * FROM character WHERE character_id=$op.recipient)[0];
            LET $valid = $fair AND $recipient!=NONE AND $recipient.account_id!=$me.account_id AND $recipient.clan=$clan AND $clan!='' AND $op.price >= $low AND $op.price <= $high;
            LET $count = (SELECT count() AS n FROM potion_offer WHERE seller=$actor GROUP ALL)[0].n ?? 0;
            IF $state.potions>0 AND $count<10 AND $op.price>0 AND $op.price<=1000000 AND (!$private OR $valid) {
                LET $scope = IF $private { $clan } ELSE { '' };
                CREATE potion_offer SET seller=$actor, offer_id=$op.nonce, price=$op.price, clan=$scope, recipient=$op.recipient;
                UPDATE $me.id SET potions-=1, outcome='Poção anunciada';
            } ELSE {
                UPDATE $me.id SET outcome='Confira poções, limite de 10 anúncios e faixa do clã';
            };
        } ELSE IF $op.kind='cancel' AND $offer.seller=$actor {
            DELETE $offer.id;
            UPDATE $me.id SET potions+=1, outcome='Poção devolvida';
        } ELSE IF $op.kind='buy' AND $seller!=NONE AND $seller.account_id!=$me.account_id AND $state.crystals >= $offer.price {
            LET $valid = $fair AND $actor=$offer.recipient AND $clan!='' AND $clan=$offer.clan AND $seller.clan=$clan AND $offer.price >= $low AND $offer.price <= $high;
            IF $offer.clan='' OR $valid {
                DELETE $offer.id;
                UPDATE $me.id SET crystals-=$offer.price, potions+=1, outcome='Poção comprada';
                UPDATE $seller.id SET earned=($seller.earned ?? 0)+$offer.price;
                IF $offer.clan='' {
                    CREATE potion_sale SET sold_at=$op.now, price=$offer.price, offer_id=$offer.offer_id;
                };
            };
        };
        LET $settled = (SELECT * FROM character WHERE character_id=$actor)[0];
        CREATE exchange_receipt SET operation=$op.nonce, actor=$actor, kind=$op.kind,
            at_seconds=$op.now, offer_id=$op.offer, recipient=$op.recipient,
            seller=$offer.seller ?? '', unit_price=$offer.price ?? $op.price,
            previous_clan=$clan, current_clan=$settled.clan ?? '',
            crystals_delta=$settled.crystals - $state.crystals,
            potions_delta=$settled.potions - $state.potions, outcome=$settled.outcome;
    };
    RETURN (SELECT crystals, potions, clan ?? '' AS clan, charm ?? false AS charm, earned ?? 0 AS earned, outcome FROM character WHERE character_id=$actor)[0];
};
