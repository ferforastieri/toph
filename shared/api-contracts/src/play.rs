use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    pub endpoint: String,
    pub ticket: String,
    pub character: BootCharacter,
    pub server_id: String,
    pub server_name: String,
    pub locale: String,
    pub exit_url: String,
    #[serde(default)]
    pub labels: BootLabels,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootCharacter {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootLabels {
    #[serde(default = "default_unsupported")]
    pub unsupported: String,
    #[serde(default = "default_error")]
    pub error: String,
    #[serde(default = "default_retry")]
    pub retry: String,
    #[serde(default = "default_exit")]
    pub exit: String,
}

impl Default for BootLabels {
    fn default() -> Self {
        Self {
            unsupported: default_unsupported(),
            error: default_error(),
            retry: default_retry(),
            exit: default_exit(),
        }
    }
}

fn default_unsupported() -> String {
    "WebGL 2 indisponível neste navegador.".into()
}
fn default_error() -> String {
    "Não foi possível manter a conexão com o jogo.".into()
}
fn default_retry() -> String {
    "Tentar novamente".into()
}
fn default_exit() -> String {
    "Voltar à conta".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portal_and_client_share_the_same_boot_format() {
        let wire = serde_json::json!({
            "endpoint":"https://example.invalid","ticket":"test","serverId":"solmar","serverName":"Solmar",
            "character":{"id":"a","name":"Asta","archetype":"warrior","level":1,"hpPercent":100,"manaPercent":50},
            "locale":"pt","exitUrl":"/pt/conta"
        });
        let boot: Boot = serde_json::from_value(wire.clone()).unwrap();
        assert!(!boot.labels.error.is_empty());
        let mut out = serde_json::to_value(boot).unwrap();
        out.as_object_mut().unwrap().remove("labels");
        assert_eq!(out, wire);
    }
}
