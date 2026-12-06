use freya::{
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

const HEADER_HEIGHT: f32 = 56.;
const COMPACT_HEADER_WIDTH: f32 = 1100.;
const COMPACT_NAV_WIDTH: f32 = 400.;
const WIDE_NAV_WIDTH: f32 = 530.;

fn silver() -> Color { Color::from_af32rgb(1., 242, 244, 248) }
fn silver_dim(alpha: f32) -> Color { Color::from_af32rgb(alpha, 242, 244, 248) }
fn active_red() -> Color { Color::from_af32rgb(1., 230, 25, 25) }
fn hover_bg() -> Color { Color::from_af32rgb(0.08, 242, 244, 248) }

#[derive(PartialEq)]
pub struct Header;

impl Component for Header {
    fn render(&self) -> impl IntoElement {
        let route = use_route::<Route>();
        let stack = use_home_stack();
        let at_home = matches!(route, Route::Home {});
        let on_versions = route == Route::Clusters {}
            || (at_home && stack.is_some_and(|s| *s.on_versions.read()));
        let on_home_art = at_home && !stack.is_some_and(|s| *s.on_versions.read());
        let mut admin_open = crate::components::use_admin();
        let mut clicks = use_state(|| (None::<std::time::Instant>, 0u8));
        let root_size = Platform::get().current_window().root_size;
        let compact = root_size.read().width < COMPACT_HEADER_WIDTH;
        let nav_width = if compact { COMPACT_NAV_WIDTH } else { WIDE_NAV_WIDTH };

        let logo = rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .height(Size::fill())
            .padding(Gaps::new_symmetric(0., 4.))
            .on_press(move |_| {
                let (next, activated) = logo_click(*clicks.peek(), std::time::Instant::now());
                clicks.set(next);
                if activated {
                    admin_open.set(true);
                }
            })
            .child(if compact {
                Icon::new(IconType::IconLogo).size(28.).color(Color::WHITE).into_element()
            } else {
                theme::wordmark(145., 24., Color::WHITE)
            });
        let nav = rect()
            .horizontal()
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .width(Size::px(nav_width))
            .child(HeaderNavLink {
                active: on_home_art,
                target: NavTarget::Home,
                nav_label: t("oneclient.components.navbar.home"),
            })
            .child(HeaderNavLink {
                active: on_versions,
                target: NavTarget::Versions,
                nav_label: t("oneclient.components.navbar.versions"),
            })
            .child(HeaderNavLink {
                active: matches!(route, Route::Browser { pick_cluster: true, .. }),
                target: NavTarget::Route(browse_target()),
                nav_label: t("oneclient.components.navbar.browse"),
            })
            .child(HeaderNavLink {
                active: route == Route::Wardrobe {},
                target: NavTarget::Route(Route::Wardrobe {}),
                nav_label: t("oneclient.components.navbar.wardrobe"),
            })
            .child(HeaderNavLink {
                active: route == Route::Account {},
                target: NavTarget::Route(Route::Account {}),
                nav_label: t("oneclient.account.title"),
            });
        let right = rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .child(HeaderUtilities { compact })
            .child(super::HeaderWindowControls);
        header_frame(logo.into_element(), nav.into_element(), right.into_element())
    }
}

/// Five presses measured from the first click, with no persistent UI hint.
fn logo_click(
    (first, count): (Option<std::time::Instant>, u8),
    now: std::time::Instant,
) -> ((Option<std::time::Instant>, u8), bool) {
    let (first, count) = if first.is_some_and(|first| now.duration_since(first) <= std::time::Duration::from_secs(3)) {
        (first, count.saturating_add(1))
    } else {
        (Some(now), 1)
    };
    if count >= 5 { ((None, 0), true) } else { ((first, count), false) }
}

/// A single, uncapped flex spacer consumes all width left by the fixed groups.
/// Keeping the drag region on that spacer prevents drag events on the controls.
fn header_frame(logo: Element, nav: Element, right: Element) -> Rect {
    rect()
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .width(Size::fill())
        .height(Size::px(HEADER_HEIGHT))
        .layer(Layer::OverlayLevel(2))
        .background(Color::from_af32rgb(1., 18, 18, 22))
        .border(crate::ui::border_all_color(1., Color::from_af32rgb(0.2, 200, 205, 215)))
        .padding(Gaps::new_symmetric(0., 16.))
        .spacing(3.)
        .child(logo)
        .child(nav)
        .child(rect().window_drag().width(Size::flex(1.)).height(Size::fill()))
        .child(right)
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
struct HeaderNavLink {
    active: bool,
    target: NavTarget,
    nav_label: &'static str,
}

impl Component for HeaderNavLink {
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
            .width(Size::flex(1.))
            .height(Size::px(36.))
            .overflow(Overflow::Clip)
            .padding(Gaps::new_symmetric(0., 7.))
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
                    .width(Size::fill())
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .font_size(text_size(13.))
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
struct HeaderUtilities {
    compact: bool,
}

impl Component for HeaderUtilities {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let current_account = use_current_account();
        let mock_badge = *crate::components::use_mock_badge().read();
        let notifications = use_notifications_snapshot();
        let unread = notifications.unread_count();
        let tasks_active = notifications
            .inbox
            .iter()
            .any(|entry| entry.is_loading && entry.progress.is_some());
        let unread_chats = use_chat_unread();
        let chat_allowed = use_chat_allowed();

        let has_account = settled_or_loading(&current_account)
            .is_none_or(|account| account.is_some_and(|account| account.is_microsoft()));

        let account = try_default_account(&current_account);
        let admin = crate::components::use_admin_data();
        let badge = account.as_ref().and_then(|account| admin.read().badges.get(&account.id.to_string()).cloned())
            .or_else(|| mock_badge.then(|| "TEST".to_string()));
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
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(2.)
            .child(ProfileCard { avatar_uuid, username, subtitle, compact: self.compact, badge })
            .child(super::navbar_button(Some(silver()))
                .tooltip(t("oneclient.components.control_center.settings"))
                .child(Icon::new(IconType::Settings02).size(18.))
                .on_press(|_| { let _ = RouterContext::get().push(Route::SettingsLauncher {}); }))
            .child(super::navbar_button(Some(silver()))
                .tooltip(t("oneclient.components.navbar.social"))
                .enabled(chat_allowed && has_account)
                .child(social_icon(unread_chats))
                .on_press(toggle_social))
            .child(super::navbar_button(Some(silver()))
                .tooltip(t("oneclient.components.navbar.notifications"))
                .child(notification_bell(unread, tasks_active))
                .on_press(open_notifications))
    }
}

/// Account profile card: avatar, username and account kind; opens the control
/// center with accounts, sign-in and quick settings
#[derive(PartialEq)]
struct ProfileCard {
    avatar_uuid: String,
    username: String,
    subtitle: &'static str,
    compact: bool,
    badge: Option<String>,
}

impl Component for ProfileCard {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);
        let dispatch = use_dispatch();
        let a11y_id = use_a11y();

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(6.)
            .padding(Gaps::new_symmetric(4., 5.))
            .corner_radius(rounded(12.))
            .background(if hovering() {
                hover_bg()
            } else {
                Color::TRANSPARENT
            })
            .cursor(CursorIcon::Pointer)
            .a11y_id(a11y_id).a11y_focusable(true).a11y_role(AccessibilityRole::Button)
            .on_press(move |_| dispatch.toggle_control_center())
            .on_pointer_over(move |_| hovering.set(true))
            .on_pointer_out(move |_| hovering.set(false))
            .child(Avatar::new(self.avatar_uuid.clone()).width(Size::px(30.)).height(Size::px(30.)))
            .child(
                rect()
                    .vertical()
                    .width(Size::px(if self.compact { 76. } else { 105. }))
                    .spacing(1.)
                    .child(
                        label()
                            .text(self.username.clone())
                            .font_size(text_size(12.))
                            .text_overflow(TextOverflow::Ellipsis)
                            .font_weight(FontWeight::MEDIUM)
                            .max_lines(1)
                            .color(silver()),
                    )
                    .child(
                        label()
                            .text(self.subtitle.to_string())
                            .font_size(text_size(10.))
                            .max_lines(1)
                            .text_overflow(TextOverflow::Ellipsis)
                            .color(silver_dim(0.7)),
                    ),
            )
            .maybe_child(self.badge.clone().map(|badge| {
                label().text(badge).font_size(text_size(9.))
                    .font_weight(FontWeight::BOLD).color(active_red()).into_element()
            }))
            .maybe_child((!self.compact).then(||
                Icon::new(IconType::ChevronRight)
                    .size(14.)
                    .color(silver_dim(0.6)).into_element(),
            ))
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

fn notification_bell(unread: usize, tasks_active: bool) -> impl IntoElement {
    rect()
        .width(Size::px(20.))
        .height(Size::px(20.))
        .child(Icon::new(IconType::Bell01).size(20.))
        .maybe_child(tasks_active.then(|| {
            rect()
                .position(Position::new_absolute().bottom(-2.).left(-2.))
                .width(Size::px(7.)).height(Size::px(7.))
                .corner_radius(rounded(4.))
                .background(active_red())
                .layer(Layer::Relative(3))
                .into_element()
        }))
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

#[cfg(test)]
mod tests {
    use super::*;
    use freya_testing::prelude::*;

    #[test]
    fn logo_requires_five_clicks_within_three_seconds() {
        let start = std::time::Instant::now();
        let mut clicks = (None, 0);
        for count in 1..=5 {
            let (next, triggered) = logo_click(clicks, start + std::time::Duration::from_millis(count * 400));
            assert_eq!(triggered, count == 5);
            clicks = next;
        }
        let (first, _) = logo_click((None, 0), start);
        let (restarted, triggered) = logo_click(first, start + std::time::Duration::from_secs(4));
        assert!(!triggered);
        assert_eq!(restarted.1, 1);
    }

    #[test]
    fn right_group_stays_at_window_edge_at_standard_and_maximized_widths() {
        for width in [800., 1200., 1920., 3840.] {
            let app = move || {
                let nav_width = if width < COMPACT_HEADER_WIDTH {
                    COMPACT_NAV_WIDTH
                } else {
                    WIDE_NAV_WIDTH
                };
                header_frame(
                    rect().width(Size::px(145.)).height(Size::px(30.)).into_element(),
                    rect().width(Size::px(nav_width)).height(Size::px(30.)).into_element(),
                    rect().width(Size::px(250.)).height(Size::px(30.))
                        .child(label().width(Size::fill()).text("right edge"))
                        .into_element(),
                )
            };
            let (test, _) = TestingRunner::new(app, Size2D::new(width, 600.), |_| {}, 1.);
            let area = test.find(|node, element| {
                Label::try_downcast(element)
                    .filter(|label| label.text.as_ref() == "right edge")
                    .map(|_| node.layout().area)
            }).expect("right group");
            assert!((area.max_x() - (width - 16.)).abs() < 1.,
                "right edge at {} for window width {}", area.max_x(), width);
        }
    }
}
