use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Vehicle {
    pub manufacturer: String,
    pub model: String,
    pub year: u32,
    pub id: Option<String>,
}

// In-memory storage for vehicles
pub type VehicleStore = Arc<Mutex<HashMap<String, Vehicle>>>;

pub fn create_store() -> VehicleStore {
    Arc::new(Mutex::new(HashMap::new()))
}

// GET all vehicles
pub async fn get_all_vehicles(
    axum::extract::State(store): axum::extract::State<VehicleStore>,
) -> Json<Vec<Vehicle>> {
    let vehicles = store.lock().unwrap();
    let vehicle_list: Vec<Vehicle> = vehicles.values().cloned().collect();
    Json(vehicle_list)
}

// GET single vehicle by ID
pub async fn get_vehicle(
    axum::extract::State(store): axum::extract::State<VehicleStore>,
    Path(id): Path<String>,
) -> Result<Json<Vehicle>, StatusCode> {
    let vehicles = store.lock().unwrap();
    vehicles
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

// POST new vehicle
pub async fn create_vehicle(
    axum::extract::State(store): axum::extract::State<VehicleStore>,
    Json(mut vehicle): Json<Vehicle>,
) -> (StatusCode, Json<Vehicle>) {
    let id = uuid::Uuid::new_v4().to_string();
    vehicle.id = Some(id.clone());
    
    let mut vehicles = store.lock().unwrap();
    vehicles.insert(id, vehicle.clone());
    
    println!("Created vehicle: {} {} ({})", vehicle.manufacturer, vehicle.model, vehicle.year);
    (StatusCode::CREATED, Json(vehicle))
}

// DELETE vehicle by ID
pub async fn delete_vehicle(
    axum::extract::State(store): axum::extract::State<VehicleStore>,
    Path(id): Path<String>,
) -> StatusCode {
    let mut vehicles = store.lock().unwrap();
    match vehicles.remove(&id) {
        Some(_) => {
            println!("Deleted vehicle with ID: {}", id);
            StatusCode::NO_CONTENT
        }
        None => StatusCode::NOT_FOUND,
    }
}
