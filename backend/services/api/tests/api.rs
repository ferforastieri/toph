use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::routing::{get, post};
use serde_json::{Value, json};
use toph_api::build_app;
use toph_api::config::{Config, DEV_DOWNLOAD_KEY};
use toph_api::state::AppState;
use toph_domain::AccountRole;
use toph_persistence::{Store, SurrealConfig};
use toph_releases::verify_download_token;
use toph_security::verify_game_ticket;
use tower::ServiceExt;

async fn setup_with_config(config: Config) -> (Router, AppState) {
    let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
    store.apply_schema().await.unwrap();
    let state = AppState::new(store, config);
    (build_app(state.clone()), state)
}

async fn setup() -> (Router, AppState) {
    setup_with_config(Config::test()).await
}

async fn request(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = if let Some(body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value)
}

async fn register_and_login(app: &Router, user_name: &str) -> (i64, String) {
    let (status, account) = request(
        app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({"userName": user_name, "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register failed: {account}");
    let account_id = account["accountId"].as_i64().unwrap();
    let (status, session) = request(
        app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"userName": user_name, "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login failed: {session}");
    (
        account_id,
        session["accessToken"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
async fn health_account_auth_and_refresh_flow() {
    let (app, _state) = setup().await;
    let (status, value) = request(&app, "GET", "/health/live", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["status"], "ok");
    let (status, _) = request(&app, "GET", "/health/ready", None, None).await;
    assert_eq!(status, StatusCode::OK);

    let (status, value) = request(
        &app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({"userName": "ab", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(value["error"], "invalid_account_name");

    let (status, account) = request(
        &app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({"userName": "Ariadne", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(account["userName"], "Ariadne");
    assert_eq!(account["role"], "Player");
    assert_eq!(account["status"], "Active");
    assert!(account["accountId"].is_i64());

    let (status, value) = request(
        &app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({"userName": "ariadne", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(value["error"], "account_name_unavailable");

    let (status, value) = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"userName": "Ariadne", "password": "senha-errada-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(value["error"], "invalid_credentials");

    let (status, session) = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"userName": "Ariadne", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let access = session["accessToken"].as_str().unwrap().to_string();
    let refresh_token = session["refreshToken"].as_str().unwrap().to_string();
    assert_eq!(session["account"]["userName"], "Ariadne");

    let (status, me) = request(&app, "GET", "/v1/auth/me", Some(&access), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["userName"], "Ariadne");
    let (status, _) = request(&app, "GET", "/v1/auth/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, refreshed) = request(
        &app,
        "POST",
        "/v1/auth/refresh",
        None,
        Some(json!({"refreshToken": refresh_token})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let new_refresh = refreshed["refreshToken"].as_str().unwrap().to_string();
    assert_ne!(new_refresh, refresh_token);

    let (status, _) = request(
        &app,
        "POST",
        "/v1/auth/refresh",
        None,
        Some(json!({"refreshToken": refresh_token})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = request(
        &app,
        "POST",
        "/v1/auth/logout",
        None,
        Some(json!({"refreshToken": new_refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn character_rules_and_game_ticket_flow() {
    let (app, _state) = setup().await;
    let (account_id, access) = register_and_login(&app, "Toph").await;

    let (status, value) = request(
        &app,
        "POST",
        "/v1/account/characters",
        Some(&access),
        Some(json!({"name": "Asta", "archetype": "paladin", "gender": "female"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(value["error"], "invalid_archetype");

    let (status, character) = request(
        &app,
        "POST",
        "/v1/account/characters",
        Some(&access),
        Some(json!({"name": "Asta", "archetype": "warrior", "gender": "female"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create failed: {character}");
    assert_eq!(character["hpPercent"], 100);
    assert_eq!(character["manaPercent"], 100);
    let character_id = character["id"].as_str().unwrap().to_string();

    let (status, value) = request(
        &app,
        "POST",
        "/v1/account/characters",
        Some(&access),
        Some(json!({"name": "asta", "archetype": "wizard", "gender": "male"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(value["error"], "character_name_unavailable");

    let (status, list) = request(&app, "GET", "/v1/account/characters", Some(&access), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (status, scheduled) = request(
        &app,
        "DELETE",
        &format!("/v1/account/characters/{character_id}"),
        Some(&access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(scheduled["deletionScheduledAt"].is_string());

    let (status, restored) = request(
        &app,
        "POST",
        &format!("/v1/account/characters/{character_id}/restore"),
        Some(&access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(restored["deletionScheduledAt"].is_null());

    for index in 0..3 {
        let (status, _) = request(
            &app,
            "POST",
            "/v1/account/characters",
            Some(&access),
            Some(json!({"name": format!("Herói{index}"), "archetype": "archer", "gender": "male"})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, value) = request(
        &app,
        "POST",
        "/v1/account/characters",
        Some(&access),
        Some(json!({"name": "Quinto", "archetype": "archer", "gender": "male"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(value["error"], "character_slots_full");

    let (status, servers) = request(&app, "GET", "/v1/game-servers", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(servers[0]["available"], true);
    let server_id = servers[0]["id"].as_str().unwrap().to_string();

    let (status, _) = request(
        &app,
        "POST",
        "/v1/game-tickets",
        None,
        Some(json!({"serverId": server_id})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, ticket) = request(
        &app,
        "POST",
        "/v1/game-tickets",
        Some(&access),
        Some(json!({"serverId": server_id})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "ticket failed: {ticket}");
    let claims = verify_game_ticket(
        toph_api::config::DEV_GAME_TICKET_KEY,
        ticket["ticket"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(claims.sub, account_id.to_string());
    assert_eq!(claims.server_id, server_id);
}

#[tokio::test]
async fn only_admin_can_balance_and_stale_edits_are_rejected() {
    let (app, state) = setup().await;
    let (id, token) = register_and_login(&app, "BalanceAdmin").await;
    let auth = Some(token.as_str());
    let path = "/v1/admin/balance";
    let soldier = "/v1/admin/balance/soldier";
    assert_eq!(
        request(&app, "GET", path, auth, None).await.0,
        StatusCode::FORBIDDEN
    );
    state
        .store
        .set_account_role(id, AccountRole::Administrator)
        .await
        .unwrap();
    let config = request(&app, "GET", path, auth, None).await.1;
    assert_eq!(config["classes"].as_object().unwrap().len(), 9);
    let mut edit =
        json!({"stats":config["classes"]["soldier"]["stats"],"reason":"Ajuste","revision":0});
    edit["stats"]["crit"] = json!(101);
    assert_eq!(
        request(&app, "PUT", soldier, auth, Some(edit.clone()))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    for revision in 0..2 {
        edit["revision"] = json!(revision);
        edit["stats"]["crit"] = json!(40 - revision);
        assert_eq!(
            request(&app, "PUT", soldier, auth, Some(edit.clone()))
                .await
                .0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            request(&app, "PUT", soldier, auth, Some(edit.clone()))
                .await
                .0,
            StatusCode::CONFLICT
        );
    }
    let config = request(&app, "GET", path, auth, None).await.1;
    assert_eq!(config["classes"]["soldier"]["stats"]["crit"], 39);
    assert_eq!(state.store.list_audit(10).await.unwrap().len(), 2);
}

#[tokio::test]
async fn realms_are_admin_created_and_independently_available() {
    let (app, state) = setup().await;
    let (account, token) = register_and_login(&app, "RealmAdmin").await;
    let auth = Some(token.as_str());
    let path = "/v1/admin/game-servers";
    let data = json!({"name":"Novo Reino","region":"br"});
    assert_eq!(
        request(&app, "POST", path, auth, Some(data.clone()))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    state
        .store
        .set_account_role(account, AccountRole::Administrator)
        .await
        .unwrap();
    let (status, realm) = request(&app, "POST", path, auth, Some(data.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{realm}");
    assert_eq!(realm["region"], "BR");
    assert_eq!(
        request(&app, "POST", path, auth, Some(data)).await.0,
        StatusCode::CONFLICT
    );
    let id = realm["id"].as_str().unwrap();
    let mut config = (*state.config).clone();
    config.routes =
        toph_protocol::play::RealmRoutes::parse(&format!("{id}=https://beta.example:4443"), true)
            .unwrap();
    let app = build_app(AppState::new(state.store.clone(), config));
    let input = json!({"serverId":id});
    let ticket = request(&app, "POST", "/v1/game-tickets", auth, Some(input.clone()))
        .await
        .1;
    assert_eq!(
        verify_game_ticket(
            toph_api::config::DEV_GAME_TICKET_KEY,
            ticket["ticket"].as_str().unwrap()
        )
        .unwrap()
        .server_id,
        id
    );
    assert_eq!(
        ticket["server"]["loginEndpoint"],
        "https://beta.example:4443"
    );
    assert_eq!(
        request(
            &app,
            "PUT",
            &format!("{path}/{id}/maintenance"),
            auth,
            Some(json!({"enabled":true,"message":"Manutenção"}))
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(&app, "POST", "/v1/game-tickets", auth, Some(input))
            .await
            .0,
        StatusCode::CONFLICT
    );
    let servers = request(&app, "GET", "/v1/game-servers", None, None).await.1;
    assert_eq!(servers[0]["available"], true);
    assert_eq!(servers[1]["available"], false);
    assert!(
        state
            .store
            .list_audit(10)
            .await
            .unwrap()
            .iter()
            .any(|a| a.action == "server.create" && a.target == id)
    );
}

#[tokio::test]
async fn news_requires_admin_and_follows_the_publication_lifecycle() {
    let (app, state) = setup().await;
    let (id, token) = register_and_login(&app, "Editor").await;
    let admin = Some(token.as_str());
    let feed = "/v1/news?locale=pt";
    let path = "/v1/admin/news";
    let mut article = json!({"locale":"pt", "title":"  Aviso  ", "category":"Portal", "scene":"solmar", "body":"Olá!"});
    assert_eq!(
        request(&app, "GET", feed, None, None).await.1,
        json!({"items":[],"hasMore":false})
    );
    for method in ["POST", "PUT", "DELETE"] {
        let uri = if method == "POST" {
            path
        } else {
            "/v1/admin/news/abc"
        };
        assert_eq!(
            request(&app, method, uri, None, Some(article.clone()))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            request(&app, method, uri, admin, Some(article.clone()))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
    }
    state
        .store
        .set_account_role(id, AccountRole::Administrator)
        .await
        .unwrap();
    for (key, value) in [
        ("locale", "fr"),
        ("title", " "),
        ("scene", "../other"),
        ("body", &"a".repeat(4001)),
    ] {
        let mut invalid = article.clone();
        invalid[key] = json!(value);
        assert_eq!(
            request(&app, "POST", path, admin, Some(invalid)).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    let (status, first) = request(&app, "POST", path, admin, Some(article.clone())).await;
    assert_eq!(status, StatusCode::CREATED, "{first}");
    assert_eq!(first["title"], "Aviso");
    let item = format!("{path}/{}", first["id"].as_str().unwrap());
    article["title"] = json!("Correção");
    assert_eq!(
        request(&app, "PUT", &item, admin, Some(article.clone()))
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    let updated = request(&app, "GET", feed, None, None).await.1;
    assert_eq!(updated["items"][0]["title"], "Correção");
    assert_eq!(updated["items"][0]["publishedAt"], first["publishedAt"]);
    assert_eq!(
        request(&app, "GET", "/v1/news?locale=es", None, None)
            .await
            .1["items"],
        json!([])
    );
    for index in 1..=3 {
        article["title"] = json!(format!("N{index}"));
        assert_eq!(
            request(&app, "POST", path, admin, Some(article.clone()))
                .await
                .0,
            StatusCode::CREATED
        );
    }
    let latest = request(&app, "GET", feed, None, None).await.1;
    assert_eq!(latest["hasMore"], true);
    assert_eq!(latest["items"][0]["title"], "N3");
    let older = "/v1/news?locale=pt&page=2";
    assert_eq!(request(&app, "GET", older, None, None).await.1, updated);
    assert_eq!(
        request(&app, "DELETE", &item, admin, None).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        request(&app, "DELETE", &item, admin, None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", older, None, None).await.1["items"],
        json!([])
    );
    let log = state.store.list_audit(20).await.unwrap();
    assert_eq!(log.len(), 6);
    for action in ["news.publish", "news.edit", "news.remove"] {
        assert!(log.iter().any(|e| e.action == action
            && e.target == first["id"]
            && e.administrator_account_id == id));
    }
}

#[tokio::test]
async fn admin_moderation_maintenance_and_ai_memory() {
    let (app, state) = setup().await;
    let (admin_id, admin_access) = register_and_login(&app, "Admin").await;
    let (player_id, player_access) = register_and_login(&app, "Player").await;
    state
        .store
        .set_account_role(admin_id, AccountRole::Administrator)
        .await
        .unwrap();

    let (status, _) = request(
        &app,
        "GET",
        "/v1/admin/overview",
        Some(&player_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, overview) =
        request(&app, "GET", "/v1/admin/overview", Some(&admin_access), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(overview["accounts"], 2);
    assert_eq!(overview["totalServers"], 1);

    let (status, page) = request(
        &app,
        "GET",
        "/v1/admin/accounts?query=Play&page=1&pageSize=20",
        Some(&admin_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0]["accountId"], player_id);

    let (status, suspended) = request(
        &app,
        "POST",
        &format!("/v1/admin/accounts/{player_id}/suspend"),
        Some(&admin_access),
        Some(json!({"reason": "teste de moderação"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(suspended["status"], "Suspended");

    let (status, value) = request(&app, "GET", "/v1/auth/me", Some(&player_access), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(value["error"], "invalid_access_token");

    let (status, value) = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"userName": "Player", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(value["error"], "account_suspended");

    let (status, _) = request(
        &app,
        "POST",
        &format!("/v1/admin/accounts/{player_id}/restore"),
        Some(&admin_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, player_session) = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"userName": "Player", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let player_access = player_session["accessToken"].as_str().unwrap().to_string();

    let server_id = "toph-alpha";
    let (status, maintenance) = request(
        &app,
        "PUT",
        &format!("/v1/admin/game-servers/{server_id}/maintenance"),
        Some(&admin_access),
        Some(json!({"enabled": true, "message": "atualizando"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(maintenance["enabled"], true);

    let (_, servers) = request(&app, "GET", "/v1/game-servers", None, None).await;
    assert_eq!(servers[0]["available"], false);
    assert_eq!(servers[0]["maintenanceMessage"], "atualizando");
    let (status, value) = request(
        &app,
        "POST",
        "/v1/game-tickets",
        Some(&player_access),
        Some(json!({"serverId": server_id})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(value["error"], "server_unavailable");

    let (status, memory) = request(
        &app,
        "POST",
        "/v1/admin/ai-memories",
        Some(&admin_access),
        Some(json!({
            "entityId": "npc-guardiao",
            "content": "O jogador ajudou a clareira.",
            "importance": 0.8,
            "tags": ["clareira"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(memory["entityId"], "npc-guardiao");

    let (status, memories) = request(
        &app,
        "GET",
        "/v1/admin/ai-memories?entityId=npc-guardiao",
        Some(&admin_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(memories.as_array().unwrap().len(), 1);

    let (status, audit) = request(
        &app,
        "GET",
        "/v1/admin/audit?take=30",
        Some(&admin_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(audit.as_array().unwrap().len() >= 3);
}

#[tokio::test]
async fn release_channel_and_download_session() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let version = "a".repeat(40);
    let channel = json!({
        "version": version,
        "totalSize": 12345,
        "manifestUrl": "https://downloads.example.com/manifest.json",
        "signatureUrl": "https://downloads.example.com/manifest.sig",
        "filesBaseUrl": "https://downloads.example.com/files/",
        "launcherUrl": "https://downloads.example.com/launcher.exe",
        "publishedAt": "2026-01-01T00:00:00Z"
    });
    let channel_service = channel.clone();
    tokio::spawn(async move {
        let app = Router::new().route(
            "/channels/alpha.json",
            get(move || {
                let body = channel_service.clone();
                async move { axum::Json(body) }
            }),
        );
        axum::serve(listener, app).await.unwrap();
    });

    let mut config = Config::test();
    config.release_channel_url = Some(format!("http://{address}/channels/alpha.json"));
    let (app, _state) = setup_with_config(config).await;
    let (_account_id, access) = register_and_login(&app, "Toph").await;

    let (status, release) = request(
        &app,
        "GET",
        "/v1/client-releases/windows/latest",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "release failed: {release}");
    assert_eq!(release["version"], version);
    assert_eq!(release["totalSize"], 12345);

    let (status, session) = request(
        &app,
        "POST",
        "/v1/client-releases/windows/download-session",
        Some(&access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "download session failed: {session}");
    let token = session["accessToken"].as_str().unwrap();
    let claims = verify_download_token(token, DEV_DOWNLOAD_KEY, &version).unwrap();
    assert!(!claims.sub.is_empty());
    assert_eq!(
        session["filesBaseUrl"],
        "https://downloads.example.com/files/"
    );
}

#[tokio::test]
async fn turnstile_is_enforced_when_secret_is_configured() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let app = Router::new().route(
            "/siteverify",
            post(|| async { axum::Json(json!({"success": true})) }),
        );
        axum::serve(listener, app).await.unwrap();
    });
    let mut config = Config::test();
    config.turnstile_secret_key = Some("turnstile-secret".into());
    config.turnstile_verify_url = Some(format!("http://{address}/siteverify"));
    let (app, _state) = setup_with_config(config).await;

    let (status, value) = request(
        &app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({"userName": "SemToken", "password": "senha-forte-123"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(value["error"], "turnstile_failed");

    let (status, _) = request(
        &app,
        "POST",
        "/v1/accounts",
        None,
        Some(json!({
            "userName": "ComToken",
            "password": "senha-forte-123",
            "turnstileToken": "token-valido"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
}
