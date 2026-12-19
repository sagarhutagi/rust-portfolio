use leptos::mount::mount_to_body;

mod app;
mod data;
mod lab;
use app::App;

fn main() {
    mount_to_body(App);
}
