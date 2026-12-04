use freya::{
    animation::*,
    prelude::*,
    router::{RouterContext, use_route},
};

use crate::{
    Route,
    components::{Avatar, Icon, IconType, use_home_stack},
    hooks::{
        settled_or_loading, try_default_account, use_active_cluster_id, use_browser_type,
        use_chat_allowed, use_chat_unread, use_clusters, use_current_account, use_dispatch,
        use_notifications_snapshot,
    },
    i18n::t,
    theme::{self, rounded, text_size},
    utils::default_cluster,
};

pub const SIDEBAR_WIDTH_PX: f32 = 210.;

const SIDEBAR_INTRO_MS: u64 = 460;
const SIDEBAR_PADDING_PX: f32 = 12.;
const NAV_ROW_HEIGHT_PX: f32 = 42.;
const LOGO_BLOCK_HEIGHT_PX: f32 = 52.;

/// Fixed dark-glass surface: #121216 at alpha 245 so the sidebar reads as a
/// solid frosted charcoal panel regardless of the active theme
fn sidebar_bg() -> Color {
    Color::from_af32rgb(0.96, 18, 18, 22)
}

/// Subtle silver hairline on the sidebar's right edge
fn sidebar_border() -> Color {
    Color::from_af32rgb(0.3, 200, 205, 215)
}

/// Bright silver-white navigation text (#F2F4F8)
fn silver() -> Color {
    Color::from_af32rgb(1., 242, 244, 248)
}

fn silver_dim(alpha: f32) -> Color {
    Color::from_af32rgb(alpha, 242, 244, 248)
}

/// Vibrant red active pill (#E61919)
fn active_red() -> Color {
    Color::from_af32rgb(1., 230, 25, 25)
}

fn hover_bg() -> Color {
    Color::from_af32rgb(0.08, 242, 244, 248)
}

#[derive(PartialEq)]
pub struct Sidebar;

impl Component for Sidebar {
    fn render(&self) -> impl IntoElement {
        let intro = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);
            AnimNum::new(0., 1.)
                .time(SIDEBAR_INTRO_MS)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let eased = intro.get().value();
        let slide = (1.0 - eased) * -SIDEBAR_WIDTH_PX;

        let route = use_route::<Route>();
        let stack = use_home_stack();
        let at_home = matches!(route, Route::Home {});
        let on_versions = route == Route::Clusters {}
            || (at_home && stack.is_some_and(|s| *s.on_versions.read()));
        let on_home_art = at_home && !stack.is_some_and(|s| *s.on_versions.read());

        rect()
            .vertical()
            .width(Size::px(SIDEBAR_WIDTH_PX))
            .min_width(Size::px(SIDEBAR_WIDTH_PX))
            .height(Size::fill())
            // Above the home artwork's Relative layers so the art can never
            // wash over the sidebar the way it did with the old top navbar's
            // siblings
            .layer(Layer::OverlayLevel(2))
            .background(sidebar_bg())
            .border(
                Border::new()
                    .fill(sidebar_border())
                    .width(1.)
                    .alignment(BorderAlignment::Inner),
            )
            .padding(Gaps::new(14., SIDEBAR_PADDING_PX, SIDEBAR_PADDING_PX, SIDEBAR_PADDING_PX))
            .spacing(4.)
            .offset_x(slide)
            .opacity(eased)
            .child(
                rect()
                    .window_drag()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .width(Size::fill())
                    .height(Size::px(LOGO_BLOCK_HEIGHT_PX))
                    .padding(Gaps::new_symmetric(0., 6.))
                    .margin(Gaps::new(0., 0., 10., 0.))
                    .child(theme::wordmark(174., 27., silver())),
            )
            .child(SidebarNavLink {
                active: on_home_art,
                target: NavTarget::Home,
                nav_label: t("oneclient.components.navbar.home"),
            })
            .child(SidebarNavLink {
                active: on_versions,
                target: NavTarget::Versions,
                nav_label: t("oneclient.components.navbar.versions"),
            })
            .child(SidebarNavLink {
                active: matches!(
                    route,
                    Route::Browser {
                        pick_cluster: true,
                        ..
                    }
                ),
                target: NavTarget::Route(browse_target()),
                nav_label: t("oneclient.components.navbar.browse"),
            })
            .child(SidebarNavLink {
                active: route == Route::Wardrobe {},
                target: NavTarget::Route(Route::Wardrobe {}),
                nav_label: t("oneclient.components.navbar.wardrobe"),
            })
            .child(rect().expanded())
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(1.))
                    .background(sidebar_border())
                    .margin(Gaps::new_symmetric(8., 0.)),
            )
            .child(SidebarBottom)
    }
}

/// Falls back active cluster then most recently played then Versions when none exist
fn browse_target() -> Route {
    let clusters = settled_or_loading(&use_clusters()).unwrap_or_default();
    let active = *use_active_cluster_id().read();
    let package_type = use_browser_type().read().clone();

    match default_cluster(clusters, active) {
        Some(cluster) => Route::Browser {
            cluster_id: cluster.id,
            package_type: crate::view::app::browser::browsable_type(&package_type, &cluster),
            pick_cluster: true,
        },
        None => Route::Clusters {},
    }
}

#[derive(PartialEq, Clone)]
enum NavTarget {
    Route(Route),
    /// Home's page, scrolled back up to the top if it was on the versions page
    Home,
    Versions,
}

#[derive(PartialEq)]
struct SidebarNavLink {
    active: bool,
    target: NavTarget,
    nav_label: &'static str,
}

impl Component for SidebarNavLink {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);
        let a11y_id = use_a11y();
        let focused = use_focus(a11y_id);

        let active = self.active;
        let target = self.target.clone();
        let stack = use_home_stack();
        let at_home = matches!(use_route::<Route>(), Route::Home {});
        let nav_label = self.nav_label;

        let background = if active {
            active_red()
        } else if hovering() || focused().is_focused() {
            hover_bg()
        } else {
            Color::TRANSPARENT
        };

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .width(Size::fill())
            .height(Size::px(NAV_ROW_HEIGHT_PX))
            .padding(Gaps::new(0., 12., 0., 16.))
            .corner_radius(rounded(10.))
            .background(background)
            .a11y_id(a11y_id)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .on_press(move |e: Event<PressEventData>| {
                e.prevent_default();
                match &target {
                    NavTarget::Route(_) if active => {}
                    NavTarget::Route(route) => {
                        let _ = RouterContext::get().push(route.clone());
                    }
                    NavTarget::Home => {
                        if let Some(stack) = stack {
                            stack.set_open(false);
                        }
                        if !at_home {
                            let _ = RouterContext::get().push(Route::Home {});
                        }
                    }
                    NavTarget::Versions => match stack {
                        Some(stack) => {
                            stack.set_open(true);
                            if !at_home {
                                let _ = RouterContext::get().push(Route::Home {});
                            }
                        }
                        None => {
                            let _ = RouterContext::get().push(Route::Clusters {});
                        }
                    },
                }
            })
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .cursor(CursorIcon::Pointer)
            .child(
                label()
                    .text(nav_label)
                    .font_size(text_size(15.))
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .color(silver()),
            )
    }
}

#[derive(PartialEq)]
struct SidebarBottom;

impl Component for SidebarBottom {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let current_account = use_current_account();
        let unread = use_notifications_snapshot().unread_count();
        let unread_chats = use_chat_unread();
        let chat_allowed = use_chat_allowed();

        let has_account = settled_or_loading(&current_account)
            .is_none_or(|account| account.is_some_and(|account| account.is_microsoft()));

        let account = try_default_account(&current_account);
        let avatar_uuid = account
            .as_ref()
            .map(|account| account.id.to_string())
            .unwrap_or_else(|| uuid::Uuid::nil().to_string());
        let username = match account.as_ref() {
            Some(account) => account.username.clone(),
            None => t("oneclient.components.control_center.not_signed_in").to_string(),
        };
        let subtitle: &'static str = match account.as_ref() {
            Some(account) if account.is_microsoft() => {
                t("oneclient.components.control_center.microsoft_account")
            }
            Some(_) => t("oneclient.components.control_center.offline_account"),
            None => t("oneclient.components.control_center.no_account"),
        };

        let social_dispatch = dispatch.clone();
        let toggle_social = move |_| {
            if crate::view::chat::is_chat_window_open() {
                crate::view::chat::open_chat_window();
            } else {
                social_dispatch.toggle_social();
            }
        };

        let notif_dispatch = dispatch.clone();
        let open_notifications = move |_| {
            notif_dispatch.toggle_notification_center();
        };

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(6.)
            .child(ProfileCard {
                avatar_uuid,
                username,
                subtitle,
            })
            .child(SettingsRow)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .cross_align(Alignment::Center)
                    .spacing(6.)
                    .child(rect().expanded())
                    .maybe_child(chat_allowed.then(|| {
                        super::navbar_button(Some(silver()))
                            .tooltip(t("oneclient.components.navbar.social"))
                            .enabled(has_account)
                            .child(social_icon(unread_chats))
                            .on_press(toggle_social)
                            .into_element()
                    }))
                    .child(
                        super::navbar_button(Some(silver()))
                            .tooltip(t("oneclient.components.navbar.notifications"))
                            .child(notification_bell(unread))
                            .on_press(open_notifications),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .main_align(Alignment::End)
                    .child(super::window_controls_with(
                        Some(silver()),
                        super::close_launcher,
                    )),
            )
    }
}

/// Account profile card: avatar, username and account kind; opens the control
/// center with accounts, sign-in and quick settings
#[derive(PartialEq)]
struct ProfileCard {
    avatar_uuid: String,
    username: String,
    subtitle: &'static str,
}

impl Component for ProfileCard {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);
        let dispatch = use_dispatch();
        let uuid = self.avatar_uuid.clone();

        rect()
            .horizontal()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(10.)
            .padding(Gaps::new_symmetric(8., 10.))
            .corner_radius(rounded(12.))
            .background(if hovering() {
                hover_bg()
            } else {
                Color::TRANSPARENT
            })
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| dispatch.toggle_control_center())
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .child(Avatar::new(uuid).width(Size::px(34.)).height(Size::px(34.)))
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.))
                    .spacing(1.)
                    .child(
                        label()
                            .text(self.username.clone())
                            .font_size(text_size(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .max_lines(1)
                            .color(silver()),
                    )
                    .child(
                        label()
                            .text(self.subtitle.to_string())
                            .font_size(text_size(11.))
                            .max_lines(1)
                            .color(silver_dim(0.55)),
                    ),
            )
            .child(
                Icon::new(IconType::ChevronRight)
                    .size(14.)
                    .color(silver_dim(0.6)),
            )
    }
}

/// Settings gear row: jumps straight into the launcher settings shell
#[derive(PartialEq)]
struct SettingsRow;

impl Component for SettingsRow {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        rect()
            .horizontal()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(10.)
            .padding(Gaps::new_symmetric(9., 12.))
            .corner_radius(rounded(10.))
            .background(if hovering() {
                hover_bg()
            } else {
                Color::TRANSPARENT
            })
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| {
                let _ = RouterContext::get().push(Route::SettingsLauncher {});
            })
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .child(
                Icon::new(IconType::Settings02)
                    .size(17.)
                    .color(silver()),
            )
            .child(
                label()
                    .text(t("oneclient.components.control_center.settings"))
                    .font_size(text_size(14.))
                    .color(silver()),
            )
    }
}

fn social_icon(unread: bool) -> impl IntoElement {
    rect()
        .width(Size::px(20.))
        .height(Size::px(20.))
        .child(Icon::new(IconType::Users01).size(20.))
        .maybe_child(unread.then(|| {
            rect()
                .position(Position::new_absolute().top(-2.).right(-2.))
                .width(Size::px(8.))
                .height(Size::px(8.))
                .corner_radius(theme::rounded(4.))
                .background(active_red())
                .layer(Layer::Relative(3))
                .into_element()
        }))
}

fn notification_bell(unread: usize) -> impl IntoElement {
    rect()
        .width(Size::px(20.))
        .height(Size::px(20.))
        .child(Icon::new(IconType::Bell01).size(20.))
        .maybe_child((unread > 0).then(|| {
            rect()
                .position(Position::new_absolute().top(-4.).right(-4.))
                .width(Size::px(16.))
                .height(Size::px(16.))
                .corner_radius(rounded(8.))
                .background(Color::from_af32rgb(1., 230, 25, 25))
                .layer(Layer::Relative(3))
                .center()
                .child(
                    label()
                        .text(if unread > 9 {
                            "9+".to_string()
                        } else {
                            unread.to_string()
                        })
                        .font_size(text_size(10.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(silver()),
                )
                .into_element()
        }))
}
