mod app;
mod components;
mod core;
mod features;
mod layouts;
mod models;
mod pages;
mod routes;
mod services;

fn main() {
    dioxus::launch(app::App);
}
