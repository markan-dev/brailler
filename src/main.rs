use crate::cmp::App;

mod cmp;
mod config;
mod core;
mod state;

fn main() {
    yew::Renderer::<App>::new().render();
}
