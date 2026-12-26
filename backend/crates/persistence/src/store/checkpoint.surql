RETURN {
    FOR $row IN $rows {
        LET $owner = (SELECT * FROM character WHERE character_id = $row.actor LIMIT 1)[0];
        IF $owner = NONE { THROW 'Unknown checkpoint owner'; };
        IF $owner.game_lease != $row.lease OR $owner.game_sequence >= $row.sequence { CONTINUE; };
        UPDATE $owner.id MERGE $row.progress;
        UPDATE $owner.id SET game_sequence=$row.sequence;
        IF $row.logout {
            UPDATE $owner.id SET game_lease=NONE, game_worker=NONE, game_until=NONE;
        } ELSE {
            UPDATE $owner.id SET game_until=time::now()+15s;
        };
        LET $previous = (SELECT VALUE id FROM character_position WHERE character_id = $row.location.character_id LIMIT 1)[0];
        IF $previous = NONE {
            CREATE character_position CONTENT $row.location;
        } ELSE {
            UPDATE $previous MERGE $row.location;
        };
    };
    RETURN true;
};
