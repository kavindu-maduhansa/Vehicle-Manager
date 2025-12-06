# 🚗 Vehicle Manager - Fullstack Rust Application

A complete fullstack web application built with Rust (Axum) backend and vanilla JavaScript frontend.

## 🎯 Features

- **Full CRUD Operations**: Create, Read, Update, and Delete vehicles
- **RESTful API**: Clean API endpoints with proper HTTP methods
- **Modern UI**: Responsive design with gradient backgrounds and smooth animations
- **In-Memory Storage**: Thread-safe vehicle storage using Arc<Mutex<HashMap>>
- **CORS Enabled**: Cross-origin resource sharing for API access
- **Static File Serving**: Serves HTML, CSS, and JavaScript files

## 🛠️ Tech Stack

### Backend
- **Axum 0.8.7**: Web framework
- **Tokio**: Async runtime
- **Tower-HTTP**: Middleware for static files and CORS
- **Serde**: JSON serialization/deserialization
- **UUID**: Unique ID generation

### Frontend
- **HTML5**: Semantic markup
- **CSS3**: Modern styling with gradients and animations
- **Vanilla JavaScript**: No frameworks, pure ES6+

## 📁 Project Structure

```
vehicle-manager-axum/
├── src/
│   ├── main.rs           # Application entry point, routing, and server setup
│   └── vehicle.rs        # Vehicle model and CRUD handlers
├── static/
│   ├── index.html        # Main HTML page
│   ├── css/
│   │   └── style.css     # Styling
│   └── js/
│       └── app.js        # Frontend logic and API calls
├── Cargo.toml            # Rust dependencies
└── README.md             # This file
```

## 🚀 Getting Started

### Prerequisites
- Rust 1.70 or higher
- Cargo

### Installation

1. Clone or navigate to the project directory:
```powershell
cd vehicle-manager-axum
```

2. Build and run the application:
```powershell
cargo run
```

3. Open your browser and navigate to:
```
http://localhost:6570
```

## 📡 API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/vehicles` | Get all vehicles |
| GET | `/vehicle/{id}` | Get a specific vehicle by ID |
| POST | `/vehicle` | Create a new vehicle |
| DELETE | `/vehicle/{id}` | Delete a vehicle by ID |

### Example API Requests

#### Create a Vehicle
```powershell
$body = @{
    manufacturer = "Honda"
    model = "Civic"
    year = 2022
} | ConvertTo-Json

Invoke-RestMethod -Uri http://localhost:6570/vehicle -Method Post -Body $body -ContentType "application/json"
```

#### Get All Vehicles
```powershell
Invoke-RestMethod -Uri http://localhost:6570/vehicles -Method Get
```

#### Delete a Vehicle
```powershell
Invoke-RestMethod -Uri http://localhost:6570/vehicle/{id} -Method Delete
```

## 🎨 Features Breakdown

### Backend Features
- **Thread-safe state management**: Uses `Arc<Mutex<HashMap>>` for safe concurrent access
- **Proper HTTP status codes**: Returns appropriate status codes (200, 201, 204, 404)
- **CORS support**: Allows cross-origin requests
- **Static file serving**: Automatically serves files from the `static` directory
- **UUID generation**: Each vehicle gets a unique identifier

### Frontend Features
- **Responsive design**: Works on desktop and mobile devices
- **Real-time updates**: Automatically refreshes the vehicle list after changes
- **Form validation**: Built-in HTML5 validation
- **User notifications**: Success/error messages for all operations
- **Confirmation dialogs**: Asks for confirmation before deleting vehicles
- **Modern UI**: Beautiful gradient design with smooth animations

## 📝 Vehicle Model

```rust
{
    "manufacturer": String,
    "model": String,
    "year": u32,
    "id": Option<String>  // Auto-generated UUID
}
```

## 🔧 Configuration

The server runs on `0.0.0.0:6570` by default. To change this, modify the address in `src/main.rs`:

```rust
let address = "0.0.0.0:YOUR_PORT";
```

## 🎓 Learning Points

This project demonstrates:
- Building RESTful APIs with Axum
- State management in async Rust
- CORS configuration
- Static file serving with Tower-HTTP
- Frontend-backend communication
- Modern CSS techniques
- Vanilla JavaScript best practices
- Error handling in Rust

## 📄 License

This project is open source and available for educational purposes.

## 🤝 Contributing

Feel free to fork, modify, and use this project as a learning resource!

## 🌟 Next Steps

Potential enhancements:
- Add persistent storage (database)
- Implement authentication
- Add update/edit functionality
- Add pagination for large vehicle lists
- Add search and filter capabilities
- Add unit tests
- Deploy to production

---

Built with ❤️ using Rust and Axum
