use axum::{
    routing::{get, post, delete},
    Router,
};
use tower_http::services::ServeDir;
use tower_http::cors::{CorsLayer, Any};

mod vehicle;

#[tokio::main]
async fn main() {
    // Create shared vehicle store
    let store = vehicle::create_store();

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Create main router with API routes and CORS
    let app = Router::new()
        .route("/vehicles", get(vehicle::get_all_vehicles))
        .route("/vehicle", post(vehicle::create_vehicle))
        .route("/vehicle/{id}", get(vehicle::get_vehicle))
        .route("/vehicle/{id}", delete(vehicle::delete_vehicle))
        .with_state(store)
        .layer(cors)
        .fallback_service(ServeDir::new("static"));

    // Define the IP and port listener (TCP)
    let address = "0.0.0.0:6570";
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    
    println!("🚀 Server running at http://localhost:6570");
    println!("📁 Static files served from /static");
    println!("🔌 API endpoints:");
    println!("   GET    /vehicles      - Get all vehicles");
    println!("   GET    /vehicle/:id   - Get vehicle by ID");
    println!("   POST   /vehicle       - Create new vehicle");
    println!("   DELETE /vehicle/:id   - Delete vehicle by ID");

    // Start the web server
    axum::serve(listener, app).await.unwrap();
}





