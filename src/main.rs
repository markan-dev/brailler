use crate::components::App;

mod components;
mod config;
mod core;
mod node;
mod state;

fn main() {
    yew::Renderer::<App>::new().render();
}
