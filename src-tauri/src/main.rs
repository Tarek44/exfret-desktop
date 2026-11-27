// Application de bureau ExFret : une fenetre native qui ouvre app.exfret.com.
// Identifiant et mot de passe se saisissent dans la fenetre ; la session est conservee entre deux ouvertures.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .run(tauri::generate_context!())
        .expect("ExFret n'a pas pu demarrer");
}
