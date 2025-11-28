use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{env, net::SocketAddr, sync::Arc, time::Duration};
use tokio::time::sleep;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    latency_ms: u64,
}

#[derive(Serialize)]
struct IntrospectResponse {
    service: &'static str,
    version: &'static str,
    endpoints: Vec<&'static str>,
}

#[derive(Deserialize)]
struct ExecuteRequest {
    #[serde(default)]
    product_id: Option<String>,
    #[serde(default)]
    quantity: Option<u32>,
    #[serde(default)]
    customer_tier: Option<String>,
}

#[derive(Serialize)]
struct ExecuteResponse {
    status: &'static str,
    price: f64,
    currency: &'static str,
    request_id: String,
}

async fn introspect() -> Json<IntrospectResponse> {
    Json(IntrospectResponse {
        service: "pricing-service",
        version: "0.1.0",
        endpoints: vec!["/introspect", "/execute"],
    })
}

async fn execute(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ExecuteRequest>,
) -> (StatusCode, Json<ExecuteResponse>) {
    // Simulate processing latency
    if state.latency_ms > 0 {
        sleep(Duration::from_millis(state.latency_ms)).await;
    }

    // Mock pricing calculation
    let base_price = 99.99;
    let quantity = payload.quantity.unwrap_or(1);
    let discount = match payload.customer_tier.as_deref() {
        Some("gold") => 0.15,
        Some("silver") => 0.10,
        Some("bronze") => 0.05,
        _ => 0.0,
    };

    let price = base_price * quantity as f64 * (1.0 - discount);
    let request_id = format!("req-{}", uuid_v4());

    (
        StatusCode::OK,
        Json(ExecuteResponse {
            status: "success",
            price,
            currency: "USD",
            request_id,
        }),
    )
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        duration.as_secs() as u32,
        (duration.subsec_nanos() >> 16) as u16,
        0x4000 | (duration.subsec_nanos() & 0x0fff) as u16,
        0x8000 | ((duration.as_nanos() >> 48) & 0x3fff) as u16,
        duration.as_nanos() as u64 & 0xffffffffffff
    )
}

async fn health() -> StatusCode {
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mock_service=info".into()),
        )
        .init();

    let latency_ms: u64 = env::var("LATENCY_MS")
        .unwrap_or_else(|_| "0".to_string())
        .parse()
        .unwrap_or(0);

    let state = Arc::new(AppState { latency_ms });

    let app = Router::new()
        .route("/health", get(health))
        .route("/introspect", get(introspect))
        .route("/execute", post(execute))
        .with_state(state);

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Mock service listening on {}", addr);
    info!("Configured latency: {}ms", latency_ms);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
