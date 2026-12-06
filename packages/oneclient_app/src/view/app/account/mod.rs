//! Local account preview. Custom PNGs are stored per account for launcher preview;
//! they do not alter Mojang's profile or inject into Minecraft.
use base64::{Engine, engine::general_purpose::STANDARD};
use bytes::Bytes;
use freya::prelude::*;
use freya::router::RouterContext;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::components::{Avatar, Button, PlayerModel, ScrollArea, TextInput};
use crate::hooks::{try_default_account, use_current_account, use_player_skin};
use crate::i18n::t;
use crate::theme::{rounded, text_size};
use crate::Route;

const MAX_PNG: usize = 1024 * 1024;
const MAX_SAVED: usize = 2 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct SavedSkin { png: String, slim: bool }

fn path(id: Uuid) -> Option<std::path::PathBuf> {
    oneclient_common::paths::data_dir().ok().map(|dir| dir.join("account-skins").join(format!("{id}.json")))
}

fn valid_png(bytes: &[u8]) -> bool {
    if bytes.len() > MAX_PNG { return false; }
    let reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let Ok((width, height)) = reader.into_dimensions() else { return false };
    width == 64 && matches!(height, 32 | 64)
        && image::load_from_memory_with_format(bytes, image::ImageFormat::Png).is_ok()
}

/// A lightweight, non-interactive preview of the upcoming categories.
#[derive(PartialEq)]
pub(crate) struct CosmeticShowcase { pub locked: bool }

impl Component for CosmeticShowcase {
    fn render(&self) -> impl IntoElement {
        let locked = self.locked;
        let cards = [t("oneclient.account.capes"), t("oneclient.account.halos"), t("oneclient.account.wings")]
            .into_iter().map(|name| {
                rect().vertical().width(Size::flex(1.)).height(Size::px(90.))
                    .main_align(Alignment::Center).cross_align(Alignment::Center).spacing(8.)
                    .corner_radius(rounded(12.))
                    .background(Color::from_af32rgb(1., 28, 28, 34))
                    .child(label().text(name).color(Color::WHITE).font_weight(FontWeight::SEMI_BOLD))
                    .maybe_child(locked.then(|| rect().padding(Gaps::new_symmetric(4., 8.))
                        .corner_radius(rounded(10.)).background(Color::from_af32rgb(1., 230, 25, 25))
                        .child(label().text(t("oneclient.account.lock_badge")).font_size(text_size(10.)).color(Color::WHITE)).into_element()))
                    .into_element()
            }).collect::<Vec<_>>();
        rect().horizontal().width(Size::fill()).spacing(8.).children(cards).into_element()
    }
}

#[derive(PartialEq)]
pub struct Account;

impl Component for Account {
    fn render(&self) -> impl IntoElement {
        let current = use_current_account();
        let account = try_default_account(&current);
        match account {
            Some(account) => rect().key(account.id.to_string()).width(Size::fill()).height(Size::fill())
                .child(AccountBody { id: account.id, username: account.username.clone(), microsoft: account.is_microsoft() })
                .into_element(),
            None => rect().width(Size::fill()).height(Size::fill()).center()
                .child(Button::new().murgi_red().text(t("oneclient.account.manage"))
                    .on_press(|_| { let _ = RouterContext::get().push(Route::SettingsAccounts {}); }))
                .into_element(),
        }
    }
}

#[derive(PartialEq)]
struct AccountBody { id: Uuid, username: String, microsoft: bool }

impl Component for AccountBody {
    fn render(&self) -> impl IntoElement {
        let id = self.id;
        let mut skin = use_state(|| None::<Bytes>);
        let mut slim = use_state(|| None::<bool>);
        let mut preview_id = use_state(|| id.to_string());
        let mut revision = use_state(|| 0u64);
        let mut message = use_state(String::new);
        let username = use_state(String::new);
        let public = crate::global_config::use_global_config().read().cosmetics_public;
        let testing = crate::components::use_admin_data().read().wardrobe_preview;

        use_hook(move || {
            spawn(async move {
                let Some(path) = path(id) else { return };
                let Ok(meta) = tokio::fs::metadata(&path).await else { return };
                if meta.len() > MAX_SAVED as u64 { return; }
                let Ok(raw) = tokio::fs::read(path).await else { return };
                let Ok(saved) = serde_json::from_slice::<SavedSkin>(&raw) else { return };
                let Ok(png) = STANDARD.decode(saved.png) else { return };
                if *revision.peek() == 0 && valid_png(&png) {
                    skin.set(Some(Bytes::from(png)));
                    slim.set(Some(saved.slim));
                }
            });
        });

        let skin_value = skin.read().clone();
        let slim_override = *slim.read();
        let current_preview = preview_id.read().clone();
        let (preview_skin, preview_slim) = use_player_skin(current_preview.clone());
        let slim_value = slim_override.unwrap_or(preview_slim);
        let player = PlayerModel::new(current_preview).height(Size::px(220.))
            .skin(Some((skin_value.clone().unwrap_or(preview_skin), slim_value)));
        let title = self.username.clone();
        let kind = if self.microsoft { t("oneclient.account.microsoft") } else { t("oneclient.account.offline") };

        ScrollArea::new().width(Size::fill()).height(Size::fill()).padding(Gaps::new_all(24.)).spacing(14.)
            .child(label().text(t("oneclient.account.title")).font_size(text_size(24.)).font_weight(FontWeight::BOLD).color(Color::WHITE))
            .child(rect().horizontal().cross_align(Alignment::Center).spacing(12.)
                .child(Avatar::new(id.to_string()).size(52.))
                .child(rect().vertical().spacing(4.).child(label().text(title).font_weight(FontWeight::BOLD).color(Color::WHITE))
                    .child(label().text(kind).color(Color::from_af32rgb(0.75, 242, 244, 248))))
                .child(Button::new().secondary().text(t("oneclient.account.manage"))
                    .on_press(|_| { let _ = RouterContext::get().push(Route::SettingsAccounts {}); })))
            .child(rect().width(Size::px(220.)).height(Size::px(220.)).corner_radius(rounded(14.))
                .background(Color::from_af32rgb(1., 18, 18, 22)).child(player))
            .child(rect().horizontal().spacing(8.)
                .child(Button::new().secondary().text(t("oneclient.account.upload")).on_press(move |_| {
                    spawn(async move {
                        let Some(file) = rfd::AsyncFileDialog::new().add_filter("PNG", &["png"]).pick_file().await else { return };
                        let Ok(meta) = tokio::fs::metadata(file.path()).await else { message.set(t("oneclient.account.invalid_skin").into()); return };
                        if meta.len() > MAX_PNG as u64 { message.set(t("oneclient.account.invalid_skin").into()); return; }
                        let Ok(data) = tokio::fs::read(file.path()).await else { message.set(t("oneclient.account.invalid_skin").into()); return };
                        if !valid_png(&data) { message.set(t("oneclient.account.invalid_skin").into()); return; }
                        let next = (*revision.peek()).wrapping_add(1);
                        revision.set(next);
                        skin.set(Some(Bytes::from(data)));
                        message.set(t("oneclient.account.preview_only").into());
                    });
                }))
                .child(Button::new().secondary().text(if slim_value { t("oneclient.account.slim") } else { t("oneclient.account.classic") })
                    .on_press(move |_| {
                        let next = !slim_value;
                        let next_revision = (*revision.peek()).wrapping_add(1);
                        revision.set(next_revision);
                        slim.set(Some(next));
                    }))
                .child(Button::new().murgi_red().text(t("oneclient.account.save")).enabled(skin_value.is_some())
                    .on_press(move |_| {
                        let selected = skin.peek().clone();
                        let is_slim = slim.peek().unwrap_or(preview_slim);
                        spawn(async move {
                            let Some(bytes) = selected else { return };
                            let Some(file) = path(id) else { message.set(t("oneclient.account.save_failed").into()); return };
                            let Some(parent) = file.parent() else { return };
                            if tokio::fs::create_dir_all(parent).await.is_err() { message.set(t("oneclient.account.save_failed").into()); return; }
                            let saved = SavedSkin { png: STANDARD.encode(&bytes), slim: is_slim };
                            let Ok(json) = serde_json::to_vec(&saved) else { message.set(t("oneclient.account.save_failed").into()); return };
                            if polyio::write_atomic(&file, json).await.is_ok() { message.set(t("oneclient.account.saved").into()); }
                            else { message.set(t("oneclient.account.save_failed").into()); }
                        });
                    })))
            .child(rect().horizontal().width(Size::fill()).spacing(8.)
                .child(TextInput::new(username).width(Size::flex(1.)).placeholder(t("oneclient.account.username_placeholder")))
                .child(Button::new().secondary().text(t("oneclient.account.preview_username")).on_press(move |_| {
                    let name = username.peek().trim().to_string();
                    let next = (*revision.peek()).wrapping_add(1);
                    revision.set(next);
                    spawn(async move {
                        let Ok(launcher) = crate::launcher::state() else { return };
                        match oneclient_mc::resolve_username(&launcher.services.requester, &name).await {
                            Ok((uuid, _)) if *revision.peek() == next => {
                                preview_id.set(uuid);
                                skin.set(None);
                                slim.set(None);
                                message.set(t("oneclient.account.username_preview").into());
                            }
                            Err(_) if *revision.peek() == next => message.set(t("oneclient.account.username_error").into()),
                            _ => {}
                        }
                    });
                })))
            .child(label().text(message.read().clone()).width(Size::fill()).font_size(text_size(12.)).color(Color::WHITE))
            .child(label().text(t("oneclient.account.preview_only")).width(Size::fill()).font_size(text_size(12.)).color(Color::from_af32rgb(0.75, 242, 244, 248)))
            .child(label().text(t("oneclient.account.cosmetics")).font_size(text_size(20.)).font_weight(FontWeight::BOLD).color(Color::WHITE))
            .child(CosmeticShowcase { locked: !public && !testing })
            .append_children((!public && !testing).then(|| rect().padding(Gaps::new_all(10.)).corner_radius(rounded(10.))
                .background(Color::from_af32rgb(1., 230, 25, 25))
                .child(label().text(t("oneclient.account.coming_soon")).color(Color::WHITE)).into_element()))
            .append_children((public || testing).then(|| Button::new().secondary().text(t("oneclient.account.open_wardrobe"))
                .on_press(|_| { let _ = RouterContext::get().push(Route::Wardrobe {}); }).into_element()))
            .into_element()
    }
}
