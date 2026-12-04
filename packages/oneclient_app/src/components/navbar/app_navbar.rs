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
    theme::{self, colors, rounded, text_size},
    utils::default_cluster,
};

pub const SIDEBAR_WIDTH_PX: f32 = 210.;

const SIDEBAR_INTRO_MS: u64 = 460;
const SIDEBAR_PADDING_PX: f32 = 12.;
const NAV_ROW_HEIGHT_PX: f32 = 42.;
const LOGO_BLOCK_HEIGHT_PX: f32 = 52.;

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
            .background(colors::page())
            .border(
                Border::new()
                    .fill(colors::component_border())
                    .width(BorderWidth {
                        top: 0.,
                        right: 1.,
                        bottom: 0.,
                        left: 0.,
                    })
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
                    .child(theme::wordmark(174., 27., colors::fg_primary())),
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
                    .background(colors::component_border())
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

        let color = if active || hovering() || focused().is_focused() {
            colors::fg_primary()
        } else {
            colors::fg_secondary()
        };

        let background = if active {
            colors::ghost_overlay()
        } else if hovering() || focused().is_focused() {
            colors::ghost_overlay_hover()
        } else {
            Color::TRANSPARENT
        };

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .width(Size::fill())
            .height(Size::px(NAV_ROW_HEIGHT_PX))
            .padding(Gaps::new(0., 12., 0., 18.))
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
            .maybe(active, |el| {
                el.child(
                    rect()
                        .width(Size::px(3.))
                        .height(Size::px(20.))
                        .position(Position::new_absolute().left(0.).top(11.))
                        .corner_radius(rounded(2.))
                        .background(colors::brand()),
                )
            })
            .child(
                label()
                    .text(nav_label)
                    .font_size(text_size(15.))
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .color(color),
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

        let account_uuid = try_default_account(&current_account)
            .map(|account| account.id.to_string())
            .unwrap_or_else(|| uuid::Uuid::nil().to_string());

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

        let control_center_dispatch = dispatch.clone();
        let open_control_center = move |_| {
            control_center_dispatch.toggle_control_center();
        };

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(6.)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .cross_align(Alignment::Center)
                    .spacing(6.)
                    .child(
                        super::navbar_button(None)
                            .overflow(Overflow::None)
                            .tooltip(t("oneclient.components.navbar.control_center"))
                            .padding(0.0)
                            .on_press(open_control_center)
                            .child(avatar_with_gear(account_uuid)),
                    )
                    .child(rect().expanded())
                    .maybe_child(chat_allowed.then(|| {
                        super::navbar_button(None)
                            .tooltip(t("oneclient.components.navbar.social"))
                            .enabled(has_account)
                            .child(social_icon(unread_chats))
                            .on_press(toggle_social)
                            .into_element()
                    }))
                    .child(
                        super::navbar_button(None)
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
                    .child(super::window_controls_with(None, super::close_launcher)),
            )
    }
}

fn avatar_with_gear(uuid: String) -> impl IntoElement {
    rect()
        .width(Size::px(28.))
        .height(Size::px(28.))
        .center()
        .child(Avatar::new(uuid).width(Size::px(28.)).height(Size::px(28.)))
        .child(
            rect()
                .position(Position::new_absolute().bottom(-7.).right(-7.))
                .width(Size::px(16.))
                .height(Size::px(16.))
                .corner_radius(rounded(7.))
                .background(colors::page_elevated())
                .border(
                    Border::new()
                        .fill(colors::component_border())
                        .width(1.)
                        .alignment(BorderAlignment::Inner),
                )
                .layer(Layer::Relative(3))
                .center()
                .child(
                    Icon::new(IconType::Settings02)
                        .size(12.)
                        .color(colors::fg_secondary()),
                ),
        )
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
                .background(colors::brand())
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
                .background(colors::danger())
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
                        .color(colors::fg_primary()),
                )
                .into_element()
        }))
}
