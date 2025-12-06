# Root URL path should fail
Invoke-RestMethod -Uri http://localhost:6570/

# Get vehicle basic example
Invoke-RestMethod -Uri http://localhost:6570/vehicle -Method Get

# Post new vehicle
Invoke-RestMethod -Uri http://localhost:6570/vehicle -Method Post

$Params = @{
    Uri = "http://localhost:6570/vehicle"
    Method = "Post"
    Body = @{
        manufacturer = "Honda"
        model        = "Civic"
        year         = 2022
    } | ConvertTo-Json
}
Invoke-RestMethod