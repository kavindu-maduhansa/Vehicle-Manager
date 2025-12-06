const API_BASE = 'http://localhost:6570';

// State management
let vehicles = [];

// DOM Elements
const vehicleForm = document.getElementById('vehicleForm');
const vehicleList = document.getElementById('vehicleList');
const notification = document.getElementById('notification');

// Initialize app
document.addEventListener('DOMContentLoaded', () => {
    loadVehicles();
    vehicleForm.addEventListener('submit', handleSubmit);
});

// Load all vehicles
async function loadVehicles() {
    try {
        const response = await fetch(`${API_BASE}/vehicles`);
        if (!response.ok) throw new Error('Failed to fetch vehicles');
        
        vehicles = await response.json();
        renderVehicles();
    } catch (error) {
        console.error('Error loading vehicles:', error);
        vehicleList.innerHTML = '<p class="loading">Failed to load vehicles. Please try again.</p>';
    }
}

// Render vehicles to the DOM
function renderVehicles() {
    if (vehicles.length === 0) {
        vehicleList.innerHTML = '<p class="loading">No vehicles found. Add your first vehicle!</p>';
        return;
    }

    vehicleList.innerHTML = vehicles.map(vehicle => `
        <div class="vehicle-card">
            <h3>${vehicle.manufacturer} ${vehicle.model}</h3>
            <p><strong>Year:</strong> ${vehicle.year}</p>
            <p class="id"><strong>ID:</strong> ${vehicle.id || 'N/A'}</p>
            <div class="vehicle-card-actions">
                <button class="btn btn-danger" onclick="deleteVehicle('${vehicle.id}')">Delete</button>
            </div>
        </div>
    `).join('');
}

// Handle form submission
async function handleSubmit(e) {
    e.preventDefault();
    
    const formData = new FormData(vehicleForm);
    const vehicle = {
        manufacturer: formData.get('manufacturer'),
        model: formData.get('model'),
        year: parseInt(formData.get('year'))
    };

    try {
        const response = await fetch(`${API_BASE}/vehicle`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(vehicle)
        });

        if (!response.ok) throw new Error('Failed to add vehicle');

        const newVehicle = await response.json();
        vehicles.push(newVehicle);
        renderVehicles();
        vehicleForm.reset();
        showNotification('Vehicle added successfully!', 'success');
    } catch (error) {
        console.error('Error adding vehicle:', error);
        showNotification('Failed to add vehicle. Please try again.', 'error');
    }
}

// Delete a vehicle
async function deleteVehicle(id) {
    if (!confirm('Are you sure you want to delete this vehicle?')) return;

    try {
        const response = await fetch(`${API_BASE}/vehicle/${id}`, {
            method: 'DELETE'
        });

        if (!response.ok) throw new Error('Failed to delete vehicle');

        vehicles = vehicles.filter(v => v.id !== id);
        renderVehicles();
        showNotification('Vehicle deleted successfully!', 'success');
    } catch (error) {
        console.error('Error deleting vehicle:', error);
        showNotification('Failed to delete vehicle. Please try again.', 'error');
    }
}

// Show notification
function showNotification(message, type) {
    notification.textContent = message;
    notification.className = `notification ${type} show`;
    
    setTimeout(() => {
        notification.classList.remove('show');
    }, 3000);
}
