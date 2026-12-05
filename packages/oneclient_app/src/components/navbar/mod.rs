mod app_navbar;
mod onboarding_navbar;

pub use app_navbar::Header as AppHeader;
pub use onboarding_navbar::OnboardingNavbar;

use freya::prelude::*;

use crate::components::{Button, Icon, IconType};
use crate::i18n::t;

pub(crate) fn navbar_button(foreground: Option<Color>) -> Button {
    Button::new()
        .ghost()
        .foreground(foreground)
        .icon()
        .width(Size::px(36.))
        .height(Size::px(36.))
}

pub fn window_controls() -> impl IntoElement {
    window_controls_with(None, close_launcher)
}

pub(crate) fn close_launcher() {
    crate::view::chat::close_chat_window();
    crate::platform::close();
}

pub fn window_controls_with(foreground: Option<Color>, on_close: fn()) -> impl IntoElement {
    let minimize = |_| {
        Platform::get().with_window(Platform::window_id(), |win| {
            win.set_minimized(true);
        });
    };

    let maximize = |_| {
        Platform::get().with_window(Platform::window_id(), |win| {
            win.set_maximized(!win.is_maximized());
        });
    };

    let close = move |_| on_close();

    rect()
        .horizontal()
        .main_align(Alignment::End)
        .cross_align(Alignment::Center)
        .spacing(8.)
        .layer(Layer::OverlayLevel(15))
        .child(
            navbar_button(foreground)
                .tooltip(t("oneclient.components.navbar.minimize"))
                .child(Icon::new(IconType::Minus))
                .on_press(minimize),
        )
        .child(
            navbar_button(foreground)
                .tooltip(t("oneclient.components.navbar.maximize"))
                .child(Icon::new(IconType::Maximize01).size(20.))
                .on_press(maximize),
        )
        .child(
            navbar_button(foreground)
                .tooltip(t("oneclient.common.close"))
                .child(Icon::new(IconType::X))
                .on_press(close),
        )
}

/// Compact titlebar controls for the main shell.
#[derive(PartialEq)]
pub(crate) struct HeaderWindowControls;

impl Component for HeaderWindowControls {
    fn render(&self) -> impl IntoElement {
        let window = Platform::get().current_window();
        let window_id = Platform::window_id();
        let size = *window.root_size.read();
        let focused = *window.is_app_focused.read();
        let mut maximized = use_state(|| false);

        // Query the native window on startup, resize, and focus changes. This also
        // catches changes initiated outside the button, e.g. the OS snap controls.
        let deps = (size.width.to_bits(), size.height.to_bits(), focused);
        use_side_effect_with_deps(&deps, move |_| {
            Platform::get().with_window(window_id, move |win| {
                maximized.set_if_modified(win.is_maximized());
            });
        });
        let is_maximized = *maximized.read();

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(0.)
            .child(
                navbar_button(Some(Color::from_af32rgb(1., 242, 244, 248)))
                    .tooltip(t("oneclient.components.navbar.minimize"))
                    .child(Icon::new(IconType::Minus))
                    .on_press(move |_| {
                        Platform::get().with_window(window_id, |win| win.set_minimized(true));
                    }),
            )
            .child(
                navbar_button(Some(Color::from_af32rgb(1., 242, 244, 248)))
                    .tooltip(if is_maximized {
                        t("oneclient.components.navbar.restore")
                    } else {
                        t("oneclient.components.navbar.maximize")
                    })
                    .child(Icon::new(if is_maximized {
                        IconType::Copy01
                    } else {
                        IconType::Maximize01
                    }).size(20.))
                    .on_press(move |_| {
                        Platform::get().with_window(window_id, move |win| {
                            win.set_maximized(!win.is_maximized());
                            // Some window managers apply the request asynchronously;
                            // the resize/focus effect reconciles the eventual state.
                            maximized.set_if_modified(win.is_maximized());
                        });
                    }),
            )
            .child(
                Button::new()
                    .murgi_close()
                    .icon()
                    .width(Size::px(36.))
                    .height(Size::px(36.))
                    .tooltip(t("oneclient.common.close"))
                    .child(Icon::new(IconType::X))
                    .on_press(|_| close_launcher()),
            )
    }
}
