mod commands;
mod error;
mod git;
mod models;
mod settings;
mod state;
mod watcher;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(|app| {
            let state = AppState::new(&app.handle()).expect("Failed to init app state");
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_repo,
            commands::clone_repo,
            commands::init_repo,
            commands::close_repo,
            commands::list_repos,
            commands::get_recent_repos,
            commands::get_theme,
            commands::set_theme,
            commands::get_status,
            commands::get_diff,
            commands::get_commit_diff,
            commands::stage_files_cmd,
            commands::unstage_files_cmd,
            commands::discard_changes_cmd,
            commands::commit_changes,
            commands::get_log,
            commands::get_graph,
            commands::search_commits,
            commands::cherry_pick_commit,
            commands::revert_commit,
            commands::get_blame,
            commands::launch_external_diff,
            commands::get_branches,
            commands::checkout_branch,
            commands::create_branch,
            commands::delete_branch,
            commands::merge_branch,
            commands::get_remotes,
            commands::get_tags,
            commands::create_tag,
            commands::delete_tag,
            commands::fetch_remote,
            commands::pull_remote,
            commands::push_remote,
            commands::launch_external_merge,
            commands::stash_save,
            commands::stash_list,
            commands::stash_pop,
            commands::stash_apply,
            commands::stash_drop,
            commands::interactive_rebase,
            commands::open_in_new_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
