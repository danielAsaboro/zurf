use axum::{
    routing::{get, post, delete},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use zev_web::{routes, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zev_web=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🦀 Starting Zev Web API Server");

    // Create app state
    let state = AppState::new();

    // Build router with all API routes
    let app = Router::new()
        // Network monitoring
        .route("/api/network/status", get(routes::network_status))

        // Transaction operations
        .route("/api/transaction/decode", post(routes::decode_transaction))
        .route("/api/transactions/history", get(routes::transaction_history))

        // Address management
        .route("/api/addresses", get(routes::list_addresses))
        .route("/api/addresses/generate", post(routes::generate_address))
        .route("/api/addresses/:id", delete(routes::delete_address))

        // Add CORS layer to allow requests from Next.js frontend
        .layer(
            CorsLayer::permissive()
        )
        .with_state(state);

    // Get bind address from environment or use default
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from((
        host.parse::<std::net::IpAddr>()
            .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1))),
        port,
    ));

    tracing::info!("🌐 Listening on http://{}", addr);
    tracing::info!("📡 Endpoints:");
    tracing::info!("  GET  /api/network/status");
    tracing::info!("  POST /api/transaction/decode");
    tracing::info!("  GET  /api/transactions/history");
    tracing::info!("  GET  /api/addresses");
    tracing::info!("  POST /api/addresses/generate");
    tracing::info!("  DELETE /api/addresses/:id");
    tracing::info!("");
    tracing::info!("✅ Server ready");

    // Create TCP listener
    let listener = tokio::net::TcpListener::bind(addr).await?;

    // Start server
    axum::serve(listener, app).await?;

    Ok(())
}
