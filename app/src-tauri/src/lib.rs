mod about;
mod ebird_app;
#[allow(dead_code)] // Internal import writes remain unavailable to IPC/UI.
mod ebird_persistence;
mod ebird_preview;
mod environment;
mod observation_journal;
mod photographs;
mod startup_error;
// Shared backup primitives; some verification APIs are reserved for later steps.
#[allow(dead_code)]
mod backup;
mod bird_app;
mod bird_module;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[allow(dead_code)]
mod bird_observations;
mod bird_photos;
#[allow(dead_code)] // Shared persistence and frozen archive contracts.
mod bird_visit_weather;
#[cfg_attr(
    not(any(target_os = "macos", target_os = "windows", target_os = "linux")),
    allow(dead_code)
)]
mod bird_weather_fetch;
mod database;
mod database_state;
mod export_app;
mod import_app;
mod journal;
mod journal_history;
mod journal_search;
#[cfg(target_os = "macos")]
mod macos_menu;
mod manual_backup;
mod species_registry;
// Open-export engine; the app boundary retains its read-only source owner.
#[allow(dead_code)]
mod open_export;
// Open-import engine; activation uses its separate import validation contract.
#[allow(dead_code)]
mod open_import;
mod panic_policy;
mod place_registry;
mod recovery;
mod restore_app;
mod startup;
// Validated weather snapshots, internal persistence and read-only UI; no network.
#[allow(dead_code)]
mod weather;
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn update_native_menu_labels(
    app: tauri::AppHandle,
    labels: std::collections::HashMap<String, String>,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return macos_menu::update_labels(&app, &labels);
    #[cfg(not(target_os = "macos"))]
    {
        // Native menu localization is macOS-only; other platforms keep existing behavior.
        let _ = (app, labels);
        Ok(())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    panic_policy::install();

    let context = tauri::generate_context!();
    // Validate before plugins can contact another instance or any journal is opened.
    environment::validate_identity(&context.config().identifier, environment::DEVELOPMENT_BUILD)
        .expect("unsafe application environment");

    #[cfg(target_os = "linux")]
    let (context, linux_windows) = {
        let mut context = context;
        let windows = &mut context.config_mut().app.windows;
        let mut linux_windows = Vec::new();
        for window in windows.iter_mut().filter(|window| window.create) {
            linux_windows.push(window.clone());
            window.create = false;
        }
        (context, linux_windows)
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(manual_backup::ManualBackupState::default())
        .manage(journal_search::SearchState::default())
        .manage(restore_app::RestoreState::default())
        .manage(import_app::ImportState::default())
        .manage(ebird_app::ImportState::default())
        .manage(database_state::DatabaseState::default())
        .manage(weather::historical::saving::PreviewState::default())
        .manage(bird_weather_fetch::PreviewState::default())
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            macos_menu::install_guarded_quit(app)?;

            use tauri::Manager;
            app.manage(bird_module::BirdModule::load(bird_module::preference_path(
                &app.path().config_dir()?,
                &app.config().identifier,
            )));
            app.manage(ebird_app::ConnectionPreference::load(
                bird_module::preference_path(&app.path().config_dir()?, &app.config().identifier),
            ));
            #[cfg(target_os = "linux")]
            for window in &linux_windows {
                // The runtime does not carry WindowConfig::data_directory into
                // WebviewAttributes. Set it directly before the WebView is built.
                let webview_data = app
                    .path()
                    .local_data_dir()?
                    .join(&window.label)
                    .join(&app.config().identifier)
                    .join("webview");
                tauri::WebviewWindowBuilder::from_config(app.handle(), window)?
                    .data_directory(webview_data)
                    .build()?;
            }

            let directory = match database::resolve_data_directory(app.handle()) {
                Ok(directory) => directory,
                Err(error) => {
                    startup_error::show(app.handle(), startup_error::Failure::from_error(&error));
                    return Ok(());
                }
            };
            if app.config().identifier != environment::PRODUCTION_ID {
                if let Some(window) = app.get_webview_window("main") {
                    window.set_title("My Nature Observations — DEV")?;
                }
                #[cfg(debug_assertions)]
                eprintln!("MNO DEV data directory: {}", directory.display());
            }
            let state = app.state::<database_state::DatabaseState>();
            match install_journal_location(&state, &directory, |location| app.manage(location)) {
                Ok(true) => (),
                Ok(false) => {
                    return Err(std::io::Error::other("database_location_already_installed").into());
                }
                Err(failure) => startup_error::show(app.handle(), failure),
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            update_native_menu_labels,
            about::open_third_party_notices,
            greet,
            environment::development_mode,
            recovery::database_mode,
            recovery::recovery_status,
            recovery::run_recovery,
            import_app::open_import_available,
            import_app::choose_open_import,
            import_app::cancel_open_import,
            import_app::activate_open_import,
            restore_app::choose_recovery_backup,
            restore_app::confirm_recovery_backup,
            restore_app::restore_available,
            restore_app::choose_restore_backup,
            restore_app::restore_selected_backup,
            restore_app::quit_after_restore,
            restore_app::close_journal_window,
            database_state::new_journal_session,
            manual_backup::create_manual_backup,
            export_app::create_open_export,
            journal_search::search_journal,
            journal_history::journal_history_overview,
            journal_history::journal_history_entries,
            journal::save_journal_entry,
            observation_journal::save_observation_journal,
            journal::delete_journal_entry,
            photographs::prepare_journal_photograph,
            photographs::select_journal_photograph,
            photographs::save_journal_with_photographs,
            photographs::get_journal_photograph,
            journal::load_journal_entry,
            journal::get_journal_entry,
            journal::read_journal_entries,
            bird_weather_fetch::preview_bird_visit_weather,
            bird_weather_fetch::review_bird_visit_weather,
            bird_weather_fetch::cancel_bird_visit_weather,
            weather::view::read_journal_weather,
            weather::view::update_manual_weather,
            weather::historical::saving::preview_historical_weather,
            weather::historical::saving::save_historical_weather,
            place_registry::create_place,
            place_registry::list_places,
            place_registry::get_place,
            place_registry::update_place,
            place_registry::delete_place,
            place_registry::read_place_usage,
            place_registry::read_journal_place_entries,
            place_registry::read_journal_place,
            place_registry::set_journal_place,
            place_registry::read_weather_default_place,
            place_registry::set_weather_default_place,
            ebird_app::ebird_connection_supported,
            ebird_app::ebird_connection_enabled,
            ebird_app::set_ebird_connection_enabled,
            ebird_app::ebird_import_epoch,
            ebird_app::review_ebird_import,
            ebird_app::confirm_ebird_import,
            ebird_app::ebird_import_status,
            ebird_app::cancel_ebird_import,
            ebird_preview::ebird_preview_available,
            ebird_preview::preview_ebird_export,
            bird_module::bird_module_supported,
            bird_module::bird_module_enabled,
            bird_module::set_bird_module_enabled,
            bird_app::bird_observations_available,
            bird_app::search_bird_species,
            bird_app::match_bird_paste_names,
            bird_photos::prepare_bird_photograph,
            bird_app::reserve_bird_creation,
            bird_app::create_journal_bird_list,
            bird_app::update_journal_bird_list,
            bird_app::delete_journal_bird_list,
            bird_app::journal_bird_list_exists,
            bird_app::read_journal_bird_lists,
            bird_app::read_bird_lists,
            bird_app::read_bird_journal_entries,
            bird_app::set_journal_bird_link,
            bird_app::read_journal_bird_list,
            journal::list_journal_entries,
            journal::list_journal_entries_for_date,
            journal::list_journal_dates_for_month
        ])
        .build(context)
        .expect("error while building tauri application")
        .run(|app, event| {
            use tauri::Manager;
            // The same reservation covers native close/menu quit and explicit exit.
            if app.state::<restore_app::RestoreState>().is_busy() {
                match event {
                    tauri::RunEvent::ExitRequested { api, .. } => api.prevent_exit(),
                    tauri::RunEvent::WindowEvent {
                        event: tauri::WindowEvent::CloseRequested { api, .. },
                        ..
                    } => api.prevent_close(),
                    _ => {}
                }
            }
        });
}

// Isolated database evolution experiment; absent from non-test builds.
#[cfg(test)]
mod compiler_probe;
#[cfg(test)]
#[path = "database/schema_v1.rs"]
mod schema_v1;

mod storage_content;

// Shared startup-to-state boundary. Only app setup supplies Tauri's state installer.
fn install_journal_location(
    state: &database_state::DatabaseState,
    directory: &std::path::Path,
    install: impl FnOnce(database::DataLocation) -> bool,
) -> Result<bool, startup_error::Failure> {
    match startup_error::initialize(state, directory)? {
        Some(path) => Ok(install(database::DataLocation::new(path))),
        None => Ok(true),
    }
}
