// Rust — routes/api.rs — Laravel API routes under /api.
use crate::{community, controllers};
use laravel::routing::Router;

pub fn register(route: &mut Router) {
    route.get("/health", controllers::health);
    route.get("/slides", controllers::slides);
    route.get("/components", controllers::components);
    route.get("/projects", controllers::projects);
    route.post("/simulate", controllers::simulate);
    route.get("/community", community::read);
    route.post("/community", community::publish);
}
