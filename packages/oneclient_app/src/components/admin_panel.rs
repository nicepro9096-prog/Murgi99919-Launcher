use std::sync::Arc;

use freya::prelude::*;
use freya::query::{Mutation, MutationCapability, MutationStateData, UseMutation, use_mutation};
use freya::router::RouterContext;
use freya::text_edit::Clipboard;
use oneclient_common::Patch;
use oneclient_core::settings::ProfileUpdate;

use crate::components::{Button, LogViewer, OverlayPopup, ScrollArea, TextInput, memory_field};
use crate::hooks::{
    mutation_error, mutation_is_running, invalidate_auth_queries, use_active_cluster_id,
    use_dispatch, use_game_snapshot, use_settings_snapshot, use_storage_action, StorageAction,
    use_current_account, try_default_account, use_clusters, settled_or_loading,
};
use crate::theme::{rounded, text_size};
use crate::Route;

/// This operation runs in the window's task scope via `mutate`, so closing the
/// panel cannot interrupt an account creation between adding and selecting it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CreateAndSwitchOffline;

impl MutationCapability for CreateAndSwitchOffline {
    type Ok = uuid::Uuid;
    type Err = oneclient_core::LauncherError;
    type Keys = String;

    async fn run(&self, username: &String) -> Result<Self::Ok, Self::Err> {
        let state = crate::launcher::state()?;
        let existing = state.auth.list_accounts().await.into_iter().find(|account| {
            !account.is_microsoft() && account.username.eq_ignore_ascii_case(username)
        });
        let account = match existing {
            Some(account) => account,
            None => state.auth.add_offline_account(username.clone()).await?,
        };
        state.auth.set_default_account(Some(account.id)).await?;
        Ok(account.id)
    }

    async fn on_settled(&self, _username: &String, result: &Result<Self::Ok, Self::Err>) {
        // Creation may have succeeded even if setting the default failed.
        invalidate_auth_queries(result.as_ref().ok().copied()).await;
    }
}

#[derive(Clone, Copy)]
struct AdminAccess {
    open: State<bool>,
    mock_badge: State<bool>,
}

pub(crate) fn use_provide_admin() -> State<bool> {
    let open = use_state(|| false);
    let mock_badge = use_state(|| false);
    use_hook(move || provide_context(AdminAccess { open, mock_badge }));
    open
}

pub(crate) fn use_admin() -> State<bool> {
    use_hook(consume_context::<AdminAccess>).open
}

pub(crate) fn use_mock_badge() -> State<bool> {
    use_hook(consume_context::<AdminAccess>).mock_badge
}

#[derive(PartialEq)]
pub(crate) struct AdminPanel {
    pub open: State<bool>,
}

impl Component for AdminPanel {
    fn render(&self) -> impl IntoElement {
        let mut open = self.open;
        if !*open.read() {
            return rect().into_element();
        }
        OverlayPopup::new()
            .on_close(move |_| open.set(false))
            .child(
                rect()
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .center()
                    .on_press(move |_| open.set(false))
                    .child(AdminContent { open }),
            )
            .into_element()
    }
}

#[derive(PartialEq)]
struct AdminContent {
    open: State<bool>,
}

impl Component for AdminContent {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let admin_state = crate::components::use_admin_data();
        let admin = admin_state.read().clone();
        let global = crate::global_config::use_global_config().read().clone();
        let mut export_message = use_state(String::new);
        let current_account = try_default_account(&use_current_account());
        let account_id = current_account.as_ref().map(|account| account.id.to_string());
        let mut version = use_state({ let value = admin.display_version.clone(); move || value });
        let mut announcement_title = use_state({ let value = admin.announcement_title.clone(); move || value });
        let mut announcement_message = use_state({ let value = admin.announcement_message.clone(); move || value });
        let settings = use_settings_snapshot().settings;
        let account_add = use_mutation(Mutation::new(CreateAndSwitchOffline));
        let name = use_state(String::new);
        let mut welcome = use_state({
            let value = settings.custom_welcome.clone().unwrap_or_default();
            move || value
        });
        let memory = use_state({
            let value = settings.global_game_settings.mem_max.map(|n| n.to_string()).unwrap_or_default();
            move || value
        });
        let mut flags = use_state({
            let value = settings.global_game_settings.launch_args.clone().unwrap_or_default();
            move || value
        });
        let clean_cache = use_storage_action();
        let cache_busy = mutation_is_running(&clean_cache);
        let mut reset_confirm = use_state(|| false);
        let mut reset_admin_confirm = use_state(|| false);
        let mut mock_badge = use_mock_badge();
        let mut open = self.open;

        let account_error = mutation_err_text(&account_add);
        let account_busy = mutation_is_running(&account_add);
        let game = use_game_snapshot();
        let selected_id = *use_active_cluster_id().read();
        let active_id = selected_id.filter(|id| game.is_running(*id))
            .or_else(|| game.running_clusters().next()).or(selected_id);
        let game_dir = settled_or_loading(&use_clusters()).unwrap_or_default().into_iter()
            .find(|cluster| Some(cluster.id) == active_id).and_then(|cluster| cluster.game_dir().ok());
        let active = active_id.is_some_and(|id| game.is_running(id));
        let lines = active_id.map(|id| game.logs_for(id)).unwrap_or_else(|| Arc::new(Vec::new()));
        let mut clear_at = use_state(|| None::<(i64, Arc<str>, usize)>);
        let marker = clear_at.read().clone();
        let skip = marker.as_ref().and_then(|(id, first, count)| {
            (Some(*id) == active_id && lines.first().is_some_and(|line| Arc::ptr_eq(line, first)))
                .then_some((*count).min(lines.len()))
        }).unwrap_or(0);
        let raw_line_count = lines.len();
        let raw_first = lines.first().cloned();
        let lines = Arc::new(lines[skip..].to_vec());
        let copy_lines = lines.clone();
        let set_memory = dispatch.clone();
        let set_flags = dispatch.clone();
        let toggle_flags = dispatch.clone();
        let performance_enabled = g1gc_position(&flags.read()).is_some();
        let set_welcome = dispatch.clone();
        let clear_welcome = dispatch.clone();
        let reset_ui = dispatch.clone();

        #[cfg(target_os = "windows")]
        let desktop_shortcut = {
            let action = dispatch.clone();
            Some(Button::new().secondary().text(crate::i18n::t("oneclient.settings.launcher.shortcut.button"))
                .on_press(move |_| action.create_desktop_shortcut()).into_element())
        };
        #[cfg(not(target_os = "windows"))]
        let desktop_shortcut = None::<Element>;

        let body = ScrollArea::new()
            .width(Size::fill())
            .height(Size::flex(1.))
            .spacing(12.)
            .scrollbar_gutter(true)
            .append_children(admin.persistence_error.clone().map(note))
            .child(heading("Global config (publication required)"))
            .child(note("Export copies a draft. Commit it to murgi_global_config.json on main to publish; no account privileges are granted."))
            .child(row()
                .child(Button::new().murgi_red().text("Export Global Config (Copy JSON)").on_press(move |_| {
                    let draft = admin_state.peek().clone();
                    let config = crate::global_config::GlobalConfig::from_admin(&draft);
                    match serde_json::to_string_pretty(&config) {
                        Ok(text) => match Clipboard::set(text) {
                            Ok(()) => export_message.set("Copied. Publish the JSON to main to apply it globally.".into()),
                            Err(error) => export_message.set(format!("Clipboard copy failed: {error:?}")),
                        },
                        Err(error) => export_message.set(format!("Could not export global config: {error}")),
                    }
                }))
                .child(Button::new().secondary().text("Load published into draft").on_press(move |_| {
                    let config = global.clone();
                    let (title, message) = config.announcement.map(|a| (a.title, a.message)).unwrap_or_default();
                    let draft_title = title.clone();
                    let draft_message = message.clone();
                    let draft_version = config.version.clone();
                    crate::components::update_admin(admin_state, |draft| {
                        draft.display_version = config.version;
                        draft.announcement_title = title;
                        draft.announcement_message = message;
                        draft.cosmetics_public = config.cosmetics_public;
                        draft.releases = config.changelogs;
                    });
                    version.set(draft_version);
                    announcement_title.set(draft_title);
                    announcement_message.set(draft_message);
                })))
            .child(note(export_message.read().clone()))
            .child(Button::new().secondary()
                .text(if admin.cosmetics_public { "Unlock Cosmetics Globally: ON (draft)" } else { "Unlock Cosmetics Globally: OFF (draft)" })
                .on_press(move |_| crate::components::update_admin(admin_state, |data| data.cosmetics_public = !data.cosmetics_public)))
            .child(heading("Draft changelog manager"))
            .child(ChangelogManager)
            .child(row()
                .child(TextInput::new(version).width(Size::flex(1.)).placeholder("Displayed client version"))
                .child(Button::new().secondary().text("Update displayed version").on_press(move |_| {
                    let value = version.peek().trim().trim_start_matches('v').chars().take(64).collect::<String>();
                    if !value.is_empty() { crate::components::update_admin(admin_state, |data| data.display_version = value); }
                })))
            .child(note("Displayed version is cosmetic; it does not change the installed binary."))
            .child(heading("Cosmetics Testing Lab"))
            .child(CosmeticsLab)
            .child(note("These capes are local launcher previews only. Halos, wings and in-game cosmetic equip are not yet implemented."))
            .child(heading("Client & UI"))
            .child(Button::new().secondary().text(if admin.wardrobe_preview { "Test Cosmetics Live: ON" } else { "Test Cosmetics Live: OFF" })
                .on_press(move |_| crate::components::update_admin(admin_state, |data| data.wardrobe_preview = !data.wardrobe_preview)))
            .child(Button::new().secondary().text(if admin.debug_hud { "Debug HUD: On" } else { "Debug HUD: Off" })
                .on_press(move |_| crate::components::update_admin(admin_state, |data| data.debug_hud = !data.debug_hud)))
            .child(note("The performance overlay displays launcher FPS and GPU cache; it does not report game FPS."))
            .child(row()
                .child(TextInput::new(announcement_title).width(Size::flex(1.)).placeholder("Announcement title"))
                .child(TextInput::new(announcement_message).width(Size::flex(1.)).placeholder("Announcement message")))
            .child(row()
                .child(Button::new().secondary().text("Set announcement").on_press(move |_| {
                    let title = announcement_title.peek().trim().chars().take(120).collect();
                    let message = announcement_message.peek().trim().chars().take(500).collect();
                    crate::components::update_admin(admin_state, |data| { data.announcement_title = title; data.announcement_message = message; });
                }))
                .child(Button::new().secondary().text("Clear announcement").on_press(move |_| {
                    crate::components::update_admin(admin_state, |data| { data.announcement_title.clear(); data.announcement_message.clear(); });
                    announcement_title.set(String::new());
                    announcement_message.set(String::new());
                })))
            .child(heading("Account"))
            .child(row()
                .child(TextInput::new(name).width(Size::flex(1.)).placeholder("Offline username"))
                .child(Button::new().murgi_red().enabled(!account_busy).text("Create & switch")
                    .on_press(move |_| {
                        let username = name.peek().trim().to_string();
                        if !username.is_empty() {
                            account_add.mutate(username);
                        }
                    }))
                .child(Button::new().secondary().text("Accounts").on_press(move |_| {
                    open.set(false);
                    let _ = RouterContext::get().push(Route::SettingsAccounts {});
                })))
            .child(Button::new().secondary()
                .text(if *mock_badge.read() { "Hide TEST badge" } else { "Show TEST badge" })
                .on_press(move |_| {
                    let next = !*mock_badge.peek();
                    mock_badge.set(next);
                }))
            .child(note("The TEST badge is visual only and does not change account authentication."))
            .child(row().children(["OWNER", "ADMIN", "DEV", "VIP", "Clear badge"].into_iter().map(|badge| {
                let id = account_id.clone();
                Button::new().secondary().enabled(id.is_some()).text(badge).on_press(move |_| {
                    if let Some(id) = id.clone() {
                        crate::components::update_admin(admin_state, |data| {
                            if badge == "Clear badge" { data.badges.remove(&id); }
                            else { data.badges.insert(id, badge.to_string()); }
                        });
                    }
                }).into_element()
            })))
            .child(note("Staff badges are local decorations, not real ranks or permissions."))
            .append_children(account_error.map(note))
            .child(heading("JVM & memory"))
            .child(row().children([2048u32, 4096, 8192, 12288].into_iter().map(|mb| {
                let dispatch = dispatch.clone();
                Button::new().secondary().enabled(mb <= crate::utils::total_ram_mb())
                    .text(format!("{} GB", mb / 1024)).on_press(move |_| {
                        dispatch.update_global_profile(ProfileUpdate { mem_max: Patch::Set(mb), ..Default::default() });
                    }).into_element()
            })))
            .child(row()
                .child(memory_field(memory, "Default", oneclient_common::default_mem_max()))
                .child(Button::new().secondary().text("Apply RAM").on_press(move |_| {
                    let text = memory.peek().trim().to_string();
                    let value = if text.is_empty() {
                        Some(Patch::Clear)
                    } else {
                        text.parse::<u32>().ok().filter(|mb| (512..=crate::utils::total_ram_mb()).contains(mb)).map(Patch::Set)
                    };
                    if let Some(mem_max) = value {
                        set_memory.update_global_profile(ProfileUpdate { mem_max, ..Default::default() });
                    }
                })))
            .child(row()
                .child(TextInput::new(flags).width(Size::flex(1.)).placeholder("Custom JVM flags"))
                .child(Button::new().secondary().text("Apply flags").on_press(move |_| {
                    let value = flags.peek().trim().to_string();
                    let launch_args = if value.is_empty() { Patch::Clear } else { Patch::Set(value) };
                    set_flags.update_global_profile(ProfileUpdate { launch_args, ..Default::default() });
                }))
                .child(Button::new().secondary().text(if performance_enabled { "Disable G1GC" } else { "Enable G1GC" }).on_press(move |_| {
                    let current = flags.peek().clone();
                    let next = toggle_g1gc(&current);
                    let launch_args = if next.is_empty() { Patch::Clear } else { Patch::Set(next.clone()) };
                    flags.set(next);
                    toggle_flags.update_global_profile(ProfileUpdate { launch_args, ..Default::default() });
                })))
            .child(note("RAM and JVM flags apply to future launches using global settings; instance overrides take precedence. G1GC benefits vary by system."))
            .child(heading("Live game logs"))
            .child(rect().width(Size::fill()).height(Size::px(160.))
                .child(LogViewer::new("Selected instance", lines).streaming(active)))
            .child(row()
                .child(Button::new().secondary().text("Copy logs").on_press(move |_| {
                    let text = copy_lines.iter().map(|line| line.as_ref()).collect::<Vec<_>>().join("\n");
                    if let Err(error) = Clipboard::set(text) {
                        tracing::warn!("clipboard copy failed: {error:?}");
                    }
                }))
                .child(Button::new().secondary().enabled(active_id.is_some()).text("Clear view").on_press(move |_| {
                    if let (Some(id), Some(first)) = (active_id, raw_first.clone()) { clear_at.set(Some((id, first, raw_line_count))); }
                }))
                .child(Button::new().danger().enabled(active).text("Force kill game").on_press(move |_| {
                    if let (Some(id), Ok(state)) = (active_id, crate::launcher::state()) {
                        if !state.games.force_kill(id) { tracing::warn!(id, "game has no tracked process to force-stop"); }
                    }
                })))
            .child(row()
                .child(Button::new().secondary().text("Launcher console").on_press(|_| {
                    crate::view::console::open_log_console();
                })))
            .child(note("Force kill stops the selected running game immediately; unsaved data may be lost. Reattached games require a verified process identity."))
            .child(heading("Local tools"))
            .append_children(desktop_shortcut)
            .child(row()
                .child(Button::new().secondary().enabled(game_dir.is_some()).text("Open game folder").on_press(move |_| {
                    if let Some(path) = &game_dir { crate::platform::open_path(&path.to_string_lossy()); }
                }))
                .child(Button::new().secondary().text("Open data folder").on_press(|_| {
                    if let Ok(path) = oneclient_common::paths::data_dir() {
                        crate::platform::open_path(&path.to_string_lossy());
                    }
                }))
            )
            .child(row()
                .child(Button::new().secondary().enabled(!cache_busy).text("Clear unused cache").on_press(move |_| {
                    clean_cache.mutate(StorageAction::CleanUnreferencedCache);
                }))
                .child(Button::new().secondary().text("Storage & caches").on_press(move |_| {
                    open.set(false);
                    let _ = RouterContext::get().push(Route::SettingsStorage {});
                }))
                .child(Button::new().danger().text(if *reset_confirm.read() { "Confirm reset UI" } else { "Reset UI" })
                    .on_press(move |_| {
                        if *reset_confirm.peek() {
                            reset_ui.reset_visual_settings();
                            reset_confirm.set(false);
                        } else {
                            reset_confirm.set(true);
                        }
                    })))
            .child(note("Cache cleanup removes unreferenced package files, not installed mods or game assets."))
            .append_children(mutation_error(&clean_cache).map(note))
            .child(Button::new().danger().text(if *reset_admin_confirm.read() { "Confirm reset all admin overrides" } else { "Reset all admin overrides" }).on_press(move |_| {
                if *reset_admin_confirm.peek() {
                    crate::components::update_admin(admin_state, |data| *data = crate::components::AdminData::default());
                    clear_welcome.set_custom_welcome(String::new());
                    mock_badge.set(false);
                    announcement_title.set(String::new());
                    announcement_message.set(String::new());
                    version.set(env!("CARGO_PKG_VERSION").to_string());
                    welcome.set(String::new());
                    reset_admin_confirm.set(false);
                } else {
                    reset_admin_confirm.set(true);
                }
            }))
            .child(note("Reset restores local admin overrides and release notes; account and game settings are not deleted."))
            .child(heading("Home message"))
            .child(row()
                .child(TextInput::new(welcome).width(Size::flex(1.)).placeholder("Optional local welcome message"))
                .child(Button::new().murgi_red().text("Save").on_press(move |_| {
                    set_welcome.set_custom_welcome(welcome.peek().clone());
                })));

        rect()
            .vertical()
            .content(Content::Flex)
            .width(Size::window_percent(85.))
            .max_width(Size::px(720.))
            .height(Size::window_percent(80.))
            .padding(Gaps::new_all(18.))
            .spacing(12.)
            .corner_radius(rounded(16.))
            .on_press(|event: Event<PressEventData>| event.stop_propagation())
            .background(Color::from_af32rgb(1., 18, 18, 22))
            .border(crate::ui::border_all_color(1., Color::from_af32rgb(0.65, 230, 25, 25)))
            .child(row()
                .child(label().text("Murgi Admin Panel").width(Size::flex(1.))
                    .font_size(text_size(20.)).font_weight(FontWeight::BOLD).color(Color::WHITE))
                .child(Button::new().murgi_red().text("Close").on_press(move |_| open.set(false))))
            .child(body)
    }
}

#[derive(PartialEq)]
struct CosmeticsLab;

impl Component for CosmeticsLab {
    fn render(&self) -> impl IntoElement {
        let account = try_default_account(&use_current_account());
        let uuid = account.map(|account| account.id.to_string()).unwrap_or_else(|| uuid::Uuid::nil().to_string());
        let mut chosen = use_state(|| 0usize);
        let selected = *chosen.read();
        let paths = ["cosmetics-test/red-cape.png", "cosmetics-test/void-cape.png", "cosmetics-test/gold-cape.png"];
        let names = ["Murgi Red Cape", "Void Dragon Cape", "Gold Crown Cape"];
        let cape = crate::AppAssets::get_bytes(paths[selected]);
        let buttons = names.into_iter().enumerate().map(|(index, name)| {
            let button = if index == selected { Button::new().murgi_red() } else { Button::new().secondary() };
            button.text(name).on_press(move |_| chosen.set(index)).into_element()
        }).collect::<Vec<_>>();
        rect().vertical().width(Size::fill()).spacing(8.)
            .child(row().children(buttons))
            .child(rect().width(Size::px(180.)).height(Size::px(220.))
                .background(Color::from_af32rgb(1., 18, 18, 22))
                .child(crate::components::PlayerModel::new(uuid).cape(cape)
                    .yaw(std::f32::consts::PI - 0.45)))
            .into_element()
    }
}

const G1GC_FLAG: &str = "-XX:+UseG1GC";

// Only match standalone, unquoted flags; preserve all other argument text.
fn g1gc_position(flags: &str) -> Option<usize> {
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in flags.char_indices() {
        if escaped { escaped = false; continue; }
        if ch == '\\' { escaped = true; continue; }
        if let Some(delimiter) = quote {
            if ch == delimiter { quote = None; }
            continue;
        }
        if ch == '\'' || ch == '"' { quote = Some(ch); continue; }
        if flags[index..].starts_with(G1GC_FLAG)
            && flags[..index].chars().next_back().is_none_or(char::is_whitespace)
            && flags[index + G1GC_FLAG.len()..].chars().next().is_none_or(char::is_whitespace)
        {
            return Some(index);
        }
    }
    None
}

fn toggle_g1gc(flags: &str) -> String {
    if let Some(index) = g1gc_position(flags) {
        format!("{}{}", &flags[..index], &flags[index + G1GC_FLAG.len()..]).trim().to_string()
    } else if flags.trim().is_empty() {
        G1GC_FLAG.to_string()
    } else {
        format!("{} {G1GC_FLAG}", flags.trim())
    }
}

fn row() -> Rect {
    rect().horizontal().content(Content::Flex).width(Size::fill()).cross_align(Alignment::Center).spacing(8.)
}

fn heading(text: &'static str) -> impl IntoElement {
    label().text(text).font_size(text_size(15.)).font_weight(FontWeight::SEMI_BOLD)
        .color(Color::from_af32rgb(1., 230, 25, 25))
}

fn note(text: impl Into<String>) -> Element {
    let text: String = text.into();
    label().text(text).width(Size::fill()).font_size(text_size(12.))
        .color(Color::from_af32rgb(0.8, 242, 244, 248)).into_element()
}

fn mutation_err_text<M>(mutation: &UseMutation<M>) -> Option<String>
where
    M: MutationCapability,
    M::Err: std::fmt::Display,
{
    match &*mutation.read().state() {
        MutationStateData::Settled { res: Err(error), .. }
        | MutationStateData::Loading { res: Some(Err(error)) } => Some(error.to_string()),
        _ => None,
    }
}

#[derive(PartialEq)]
struct ChangelogManager;

impl Component for ChangelogManager {
    fn render(&self) -> impl IntoElement {
        let data = crate::components::use_admin_data();
        let releases = data.read().releases.clone();
        let mut version = use_state(String::new);
        let mut tag = use_state(String::new);
        let mut body = use_state(String::new);
        let mut editing = use_state(|| None::<usize>);
        let mut error = use_state(String::new);
        let editing_index = *editing.read();
        let items = releases.into_iter().enumerate().map(|(index, entry)| {
            let edit_entry = entry.clone();
            let title = if entry.tag.is_empty() { entry.version } else { format!("{} · {}", entry.version, entry.tag) };
            row()
                .child(label().text(title).width(Size::flex(1.)).color(Color::WHITE))
                .child(Button::new().secondary().text("Edit").on_press(move |_| {
                    version.set(edit_entry.version.clone());
                    tag.set(edit_entry.tag.clone());
                    body.set(edit_entry.body.clone());
                    editing.set(Some(index));
                    error.set(String::new());
                }))
                .child(Button::new().murgi_red().text("Delete").on_press(move |_| {
                    crate::components::update_admin(data, |state| {
                        if index < state.releases.len() { state.releases.remove(index); }
                    });
                    editing.set(None);
                    version.set(String::new()); tag.set(String::new()); body.set(String::new());
                }))
                .into_element()
        }).collect::<Vec<_>>();
        rect().vertical().width(Size::fill()).spacing(8.)
            .children(items)
            .child(row()
                .child(TextInput::new(version).width(Size::flex(1.)).placeholder("Version number"))
                .child(TextInput::new(tag).width(Size::flex(1.)).placeholder("Tag / badge")))
            .child(TextInput::new(body).width(Size::fill()).multiline(true).auto_grow(120.).placeholder("Release notes"))
            .child(row()
                .child(Button::new().murgi_red().text(if editing_index.is_some() { "Save Changelog" } else { "Add Changelog" })
                    .on_press(move |_| {
                        let entry = crate::components::ReleaseNote {
                            version: version.peek().trim().chars().take(64).collect(),
                            tag: tag.peek().trim().chars().take(64).collect(),
                            body: body.peek().trim().chars().take(16000).collect(),
                        };
                        if entry.version.is_empty() || entry.body.is_empty() {
                            error.set("Version and release notes are required.".into());
                            return;
                        }
                        let edit_index = *editing.peek();
                        crate::components::update_admin(data, |state| {
                            match edit_index {
                                Some(index) if index < state.releases.len() => state.releases[index] = entry,
                                None => state.releases.insert(0, entry),
                                _ => {}
                            }
                        });
                        version.set(String::new()); tag.set(String::new()); body.set(String::new());
                        editing.set(None); error.set(String::new());
                    }))
                .child(Button::new().secondary().text("Cancel edit").enabled(editing_index.is_some())
                    .on_press(move |_| {
                        editing.set(None); version.set(String::new()); tag.set(String::new()); body.set(String::new()); error.set(String::new());
                    })))
            .child(note(error.read().clone()))
            .into_element()
    }
}

#[cfg(test)]
mod admin_tests {
    use super::toggle_g1gc;

    #[test]
    fn performance_toggle_keeps_other_flags() {
        assert_eq!(toggle_g1gc("-Dexample=true"), "-Dexample=true -XX:+UseG1GC");
        assert_eq!(toggle_g1gc("-Dexample=true -XX:+UseG1GC"), "-Dexample=true");
        assert_eq!(toggle_g1gc(""), "-XX:+UseG1GC");
        assert_eq!(toggle_g1gc("-Dname=\"two  spaces\" -XX:+UseG1GC"), "-Dname=\"two  spaces\"");
    }
}
