#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountRole {
    Player,
    Administrator,
}

impl AccountRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "Player",
            Self::Administrator => "Administrator",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "Player" => Some(Self::Player),
            "Administrator" => Some(Self::Administrator),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    Active,
    Suspended,
}

impl AccountStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Suspended => "Suspended",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "Active" => Some(Self::Active),
            "Suspended" => Some(Self::Suspended),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Account {
    pub account_id: i64,
    pub user_name: String,
    pub normalized_user_name: String,
    pub password_hash: String,
    pub role: AccountRole,
    pub status: AccountStatus,
    pub suspension_reason: Option<String>,
    pub suspended_at: Option<String>,
    pub created_at: String,
}

impl Account {
    pub fn new(
        account_id: i64,
        user_name: &str,
        password_hash: String,
        created_at: String,
    ) -> Self {
        let user_name = user_name.trim().to_string();
        Self {
            account_id,
            normalized_user_name: normalize_user_name(&user_name),
            user_name,
            password_hash,
            role: AccountRole::Player,
            status: AccountStatus::Active,
            suspension_reason: None,
            suspended_at: None,
            created_at,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == AccountStatus::Active
    }

    pub fn promote(&mut self) {
        self.role = AccountRole::Administrator;
    }

    pub fn suspend(&mut self, reason: &str, when: String) {
        self.status = AccountStatus::Suspended;
        self.suspension_reason = Some(reason.trim().to_string());
        self.suspended_at = Some(when);
    }

    pub fn restore(&mut self) {
        self.status = AccountStatus::Active;
        self.suspension_reason = None;
        self.suspended_at = None;
    }
}

pub fn normalize_user_name(user_name: &str) -> String {
    user_name.trim().to_uppercase()
}

pub fn validate_user_name(user_name: &str) -> bool {
    let value = user_name.trim();
    value.len() >= 3
        && value.chars().count() <= 32
        && value.chars().all(|character| character.is_alphanumeric())
}

pub fn validate_password(password: &str) -> bool {
    let length = password.chars().count();
    (10..=200).contains(&length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_name_is_normalized_and_validated() {
        assert!(!validate_user_name("Ariadne_01"));
        assert!(validate_user_name("Ariadne01"));
        assert!(validate_user_name("  Ariadne01  "));
        assert!(!validate_user_name("ab"));
        assert!(!validate_user_name("nome com espaço"));
        assert_eq!(normalize_user_name("  Toph "), "TOPH");
    }

    #[test]
    fn password_requires_minimum_length() {
        assert!(!validate_password("short"));
        assert!(validate_password("0123456789"));
        assert!(!validate_password(&"a".repeat(201)));
    }

    #[test]
    fn account_lifecycle_changes_status() {
        let mut account = Account::new(42, "Toph", "hash".into(), "2026-01-01T00:00:00Z".into());
        assert!(account.is_active());
        assert_eq!(account.role, AccountRole::Player);
        account.promote();
        assert_eq!(account.role, AccountRole::Administrator);
        account.suspend("motivo", "2026-01-02T00:00:00Z".into());
        assert!(!account.is_active());
        assert_eq!(account.suspension_reason.as_deref(), Some("motivo"));
        account.restore();
        assert!(account.is_active());
        assert!(account.suspension_reason.is_none());
    }
}
