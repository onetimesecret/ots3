use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;
use anyhow::Result;

#[derive(Debug, Deserialize)]
pub struct ClipRequest {
    pub url: String,
    pub title: String,
    pub content: String,
    pub html: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ClipResponse {
    pub success: bool,
    pub message: String,
    pub node_id: Option<String>,
}

async fn handle_clip(Json(payload): Json<ClipRequest>) -> impl IntoResponse {
    tracing::info!("Received clip request for URL: {}", payload.url);

    // TODO: Process the clipped content
    // - Generate hash
    // - Store in database
    // - Extract entities
    // - Generate embeddings

    let response = ClipResponse {
        success: true,
        message: "Clip saved successfully".to_string(),
        node_id: Some("placeholder-id".to_string()),
    };

    (StatusCode::OK, Json(response))
}

pub async fn start_clipper_server() -> Result<()> {
    let app = Router::new()
        .route("/clip", post(handle_clip))
        .layer(CorsLayer::permissive());

    let addr = "127.0.0.1:11416";
    tracing::info!("Starting web clipper server on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
