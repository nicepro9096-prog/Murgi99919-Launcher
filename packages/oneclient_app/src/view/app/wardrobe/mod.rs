mod page;
mod parts;
mod preview;

use freya::prelude::*;
use freya::router::RouterContext;
use crate::components::{Button, use_admin_data};
use crate::theme::{rounded, text_size};
use crate::i18n::t;
use crate::Route;

#[derive(PartialEq)]
pub struct Wardrobe;

impl Component for Wardrobe {
    fn render(&self) -> impl IntoElement {
        let preview = use_admin_data().read().wardrobe_preview;
        let public = crate::global_config::use_global_config().read().cosmetics_public;
        if preview || public {
            return page::Wardrobe.into_element();
        }
        rect()
            .width(Size::fill()).height(Size::fill()).center()
            .background(Color::from_af32rgb(1., 18, 18, 22))
            .child(rect()
                .vertical().cross_align(Alignment::Center).spacing(18.)
                .width(Size::percent(85.)).max_width(Size::px(660.))
                .padding(Gaps::new_all(32.)).corner_radius(rounded(20.))
                .background(Color::from_af32rgb(0.90, 18, 18, 22))
                .backdrop_blur(16.)
                .border(crate::ui::border_all_color(1., Color::from_af32rgb(1., 42, 42, 53)))
                .child(rect().padding(Gaps::new_symmetric(6., 12.))
                    .corner_radius(rounded(20.)).background(Color::from_af32rgb(1., 230, 25, 25))
                    .child(label().text(t("oneclient.account.lock_badge")).font_size(text_size(11.))
                        .font_weight(FontWeight::BOLD).color(Color::WHITE)))
                .child(label().text(t("oneclient.account.wardrobe_coming_soon")).font_size(text_size(30.))
                    .font_weight(FontWeight::BOLD).color(Color::from_af32rgb(1., 242, 244, 248)))
                .child(super::account::CosmeticShowcase { locked: true })
                .child(label().text(t("oneclient.account.coming_soon"))
                    .width(Size::fill()).text_align(TextAlign::Center).font_size(text_size(14.))
                    .color(Color::from_af32rgb(1., 160, 166, 181)))
                .child(Button::new().murgi_red().text(t("oneclient.account.back_home")).on_press(|_| {
                    let _ = RouterContext::get().push(Route::Home {});
                })))
            .into_element()
    }
}
