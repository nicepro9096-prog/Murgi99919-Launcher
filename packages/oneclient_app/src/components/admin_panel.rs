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
        let settings = use_settings_snapshot().settings;
        let account_add = use_mutation(Mutation::new(CreateAndSwitchOffline));
        let name = use_state(String::new);
        let welcome = use_state({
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
        let mut mock_badge = use_mock_badge();
        let mut open = self.open;

        let account_error = mutation_err_text(&account_add);
        let account_busy = mutation_is_running(&account_add);
        let game = use_game_snapshot();
        let active_id = *use_active_cluster_id().read();
        let active = active_id.is_some_and(|id| game.stage(id).is_some());
        let lines = active_id.map(|id| game.logs_for(id)).unwrap_or_else(|| Arc::new(Vec::new()));
        let copy_lines = lines.clone();
        let kill = dispatch.clone();
        let set_memory = dispatch.clone();
        let set_flags = dispatch.clone();
        let reset_flags = dispatch.clone();
        let set_welcome = dispatch.clone();
        let reset_ui = dispatch.clone();

        let body = ScrollArea::new()
            .width(Size::fill())
            .height(Size::flex(1.))
            .spacing(12.)
            .scrollbar_gutter(true)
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
            .append_children(account_error.map(note))
            .child(heading("JVM & memory"))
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
                .child(Button::new().secondary().text("G1GC preset").on_press(move |_| {
                    flags.set("-XX:+UseG1GC".to_string());
                    reset_flags.update_global_profile(ProfileUpdate {
                        launch_args: Patch::Set("-XX:+UseG1GC".to_string()),
                        ..Default::default()
                    });
                })))
            .child(note("RAM uses MB. The G1GC preset replaces custom JVM flags; results vary by system."))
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
                .child(Button::new().danger().enabled(active).text("Stop game").on_press(move |_| {
                    if let Some(id) = active_id { kill.kill_cluster(id); }
                }))
                .child(Button::new().secondary().text("Launcher logs folder").on_press(|_| {
                    if let Ok(path) = oneclient_common::paths::logs_dir() {
                        crate::platform::open_path(&path.to_string_lossy());
                    }
                })))
            .child(note("Stop requests a graceful shutdown, with a forced fallback if needed."))
            .child(heading("Local tools"))
            .child(row()
                .child(Button::new().secondary().text("Open data folder").on_press(|_| {
                    if let Ok(path) = oneclient_common::paths::data_dir() {
                        crate::platform::open_path(&path.to_string_lossy());
                    }
                }))
                .child(Button::new().secondary().enabled(!cache_busy).text("Clean unused mods").on_press(move |_| {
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
            .append_children(mutation_error(&clean_cache).map(note))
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
