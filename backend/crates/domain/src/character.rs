pub const MAX_CHARACTERS_PER_ACCOUNT: usize = 4;
pub const DELETION_GRACE_DAYS: i64 = 7;
pub const ARCHETYPES: &[&str] = &[
    "warrior", "guardian", "thief", "priest", "wizard", "archer", "idoll", "magician", "soldier",
];
pub const GENDERS: &[&str] = &["male", "female"];

pub struct CharacterRules;

impl CharacterRules {
    pub const MAX_CHARACTERS_PER_ACCOUNT: usize = MAX_CHARACTERS_PER_ACCOUNT;
    pub const DELETION_GRACE_DAYS: i64 = DELETION_GRACE_DAYS;

    pub fn validate(name: &str, archetype: &str, gender: &str) -> Result<(), &'static str> {
        let trimmed = name.trim();
        let length = trimmed.chars().count();
        if !(3..=24).contains(&length)
            || !trimmed.chars().all(|character| character.is_alphanumeric())
        {
            return Err("invalid_character_name");
        }
        if !ARCHETYPES.contains(&archetype) {
            return Err("invalid_archetype");
        }
        if !GENDERS.contains(&gender) {
            return Err("invalid_gender");
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Character {
    pub character_id: String,
    pub account_id: i64,
    pub name: String,
    pub normalized_name: String,
    pub archetype: String,
    pub gender: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub created_at: String,
    pub deletion_scheduled_at: Option<String>,
}

impl Character {
    pub fn new(
        character_id: String,
        account_id: i64,
        name: &str,
        archetype: &str,
        gender: &str,
        created_at: String,
    ) -> Self {
        let name = name.trim().to_string();
        Self {
            normalized_name: name.to_uppercase(),
            character_id,
            account_id,
            name,
            archetype: archetype.to_string(),
            gender: gender.to_string(),
            level: 1,
            hp_percent: 100,
            mana_percent: 100,
            created_at,
            deletion_scheduled_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_character_fields() {
        assert!(CharacterRules::validate("Asta", "warrior", "female").is_ok());
        assert_eq!(
            CharacterRules::validate("A", "warrior", "female"),
            Err("invalid_character_name")
        );
        assert_eq!(
            CharacterRules::validate("Asta", "paladin", "female"),
            Err("invalid_archetype")
        );
        assert_eq!(
            CharacterRules::validate("Asta", "warrior", "other"),
            Err("invalid_gender")
        );
        assert_eq!(
            CharacterRules::validate("Asta 2", "warrior", "female"),
            Err("invalid_character_name")
        );
    }
}
