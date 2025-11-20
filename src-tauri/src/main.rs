// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod menu;
mod search;
mod nlp;
mod commands;
mod clipper;

use tauri::{Manager, SystemTray};
use tracing_subscriber;

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Build Tauri application
    tauri::Builder::default()
        .setup(|app| {
            // Initialize database
            let app_handle = app.handle();
            db::init_database(&app_handle)?;

            // Start web clipper server
            tokio::spawn(async {
                if let Err(e) = clipper::start_clipper_server().await {
                    tracing::error!("Failed to start clipper server: {}", e);
                }
            });

            Ok(())
        })
        .menu(menu::build_menu())
        .system_tray(SystemTray::new())
        .on_system_tray_event(menu::handle_tray_event)
        .invoke_handler(tauri::generate_handler![
            commands::add_node,
            commands::add_edge,
            commands::search_nodes,
            commands::get_graph,
            commands::import_file,
            commands::export_graph,
            commands::get_node_embeddings,
            commands::similar_nodes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
