use axum::Router;
use axum::body::Body;
use axum::extract::Path;
use axum::http::header::{CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::any;
use serde_json::json;
use tokio::net::TcpListener;
use toph_download::config::DownloadConfig;
use toph_download::{DownloadState, build_app};
use toph_releases::issue_download_token;

async fn start(app: Router) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    port
}

fn upstream_app() -> Router {
    Router::new()
        .route(
            "/channels/alpha.json",
            any(|| async {
                axum::Json(json!({
                    "version": "a".repeat(40),
                    "totalSize": 10,
                    "manifestUrl": "https://downloads.example.com/manifest.json",
                    "signatureUrl": "https://downloads.example.com/manifest.sig",
                    "filesBaseUrl": "https://downloads.example.com/files/",
                    "launcherUrl": "https://downloads.example.com/launcher.exe",
                    "publishedAt": "2026-01-01T00:00:00Z"
                }))
            }),
        )
        .route(
            "/releases/{sha}/launcher/TophLauncher.exe",
            any(|| async {
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "application/octet-stream")
                    .body(Body::from("LAUNCHER"))
                    .unwrap()
            }),
        )
        .route(
            "/releases/{sha}/client/{*path}",
            any(
                |Path((_sha, _path)): Path<(String, String)>, headers: HeaderMap| async move {
                    if headers.get(RANGE).and_then(|value| value.to_str().ok()) == Some("bytes=2-5")
                    {
                        return Response::builder()
                            .status(StatusCode::PARTIAL_CONTENT)
                            .header(CONTENT_RANGE, "bytes 2-5/10")
                            .header(CONTENT_LENGTH, "4")
                            .body(Body::from("2345"))
                            .unwrap();
                    }
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(CONTENT_LENGTH, "10")
                        .header("content-type", "text/plain")
                        .header("etag", "\"abc\"")
                        .body(Body::from("0123456789"))
                        .unwrap()
                },
            ),
        )
}

#[tokio::test]
async fn download_service_proxies_public_and_protected_objects() {
    let upstream_port = start(upstream_app()).await;
    let key = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=".to_string();
    let config = DownloadConfig::test(format!("http://127.0.0.1:{upstream_port}"), key.clone());
    let port = start(build_app(DownloadState::new(config))).await;
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::new();
    let sha = "a".repeat(40);

    let response = client
        .get(format!("{base}/channels/alpha.json"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .headers()
            .get("cache-control")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("max-age=30")
    );
    assert!(response.text().await.unwrap().contains(&sha));

    let response = client
        .head(format!("{base}/channels/alpha.json"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.bytes().await.unwrap().is_empty());

    let response = client
        .get(format!("{base}/releases/{sha}/launcher/TophLauncher.exe"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/vnd.microsoft.portable-executable"
    );
    assert!(
        response
            .headers()
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("TophLauncher.exe")
    );
    assert_eq!(response.text().await.unwrap(), "LAUNCHER");

    let client_url = format!("{base}/releases/{sha}/client/files/hello.txt");
    let response = client.get(&client_url).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.json::<serde_json::Value>().await.unwrap()["error"],
        "download_authorization_required"
    );

    let response = client
        .get(&client_url)
        .header("authorization", "Bearer token-invalido")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        response.json::<serde_json::Value>().await.unwrap()["error"],
        "invalid_download_authorization"
    );

    let (token, _) = issue_download_token(&key, 42, &sha).unwrap();
    let response = client
        .get(&client_url)
        .header("authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get("etag").unwrap(), "\"abc\"");
    assert_eq!(response.text().await.unwrap(), "0123456789");

    let response = client
        .get(&client_url)
        .header("authorization", format!("Bearer {token}"))
        .header("range", "bytes=2-5")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        response.headers().get("content-range").unwrap(),
        "bytes 2-5/10"
    );
    assert_eq!(response.text().await.unwrap(), "2345");

    let response = client
        .head(&client_url)
        .header("authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.bytes().await.unwrap().is_empty());

    let response = client
        .get(format!("{base}/releases/{sha}/client/files/..%2Fsecret"))
        .header("authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let response = client
        .post(format!("{base}/channels/alpha.json"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
