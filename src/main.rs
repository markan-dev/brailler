use crate::components::Root;

mod components;
mod config;
mod core;
mod node;
mod state;

fn main() {
    yew::Renderer::<Root>::new().render();
}
