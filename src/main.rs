#![windows_subsystem = "windows"]

mod app;
mod bookmarks;
mod downloads;
mod extensions;
mod history;
mod log;
mod permissions;
mod policies;
mod profiles;
mod session;
mod settings;
mod tabs;
mod toolbar;
mod webview;
mod window;

fn main() {
    if let Err(e) = app::run() {
        // Only reachable in debug; release has no console.
        eprintln!("Fatal: {e:?}");
        std::process::exit(1);
    }
}
