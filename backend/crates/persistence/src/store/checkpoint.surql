RETURN {
    FOR $row IN $rows {
        LET $owner = (SELECT VALUE id FROM character WHERE character_id = $row.actor LIMIT 1)[0];
        IF $owner = NONE { THROW 'Unknown checkpoint owner'; };
        UPDATE $owner MERGE $row.progress;
        LET $previous = (SELECT VALUE id FROM character_position WHERE character_id = $row.location.character_id LIMIT 1)[0];
        IF $previous = NONE {
            CREATE character_position CONTENT $row.location;
        } ELSE {
            UPDATE $previous MERGE $row.location;
        };
    };
    RETURN true;
};
