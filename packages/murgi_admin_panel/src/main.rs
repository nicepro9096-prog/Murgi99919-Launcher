#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]
#![recursion_limit = "256"]
mod config;
use config::{Announcement, Config, ReleaseNote};
use freya::prelude::*;

struct AdminApp;
impl App for AdminApp {
    fn render(&self) -> impl IntoElement { AdminScreen }
}

fn field(value: State<String>, hint: &'static str) -> Input {
    Input::new(value).width(Size::fill()).padding(Gaps::new_all(10.))
        .background(Color::from_af32rgb(1., 35, 35, 41)).color(Color::WHITE)
        .placeholder(hint)
}
fn button(title: &'static str, handler: impl FnMut(Event<PressEventData>) + 'static) -> impl IntoElement {
    rect().padding(Gaps::new_all(10.)).corner_radius(CornerRadius::new_all(8.))
        .background(Color::from_af32rgb(1., 230, 25, 25)).on_press(handler)
        .child(label().text(title).color(Color::WHITE))
}

#[derive(Clone, PartialEq)]
struct AdminScreen;
impl Component for AdminScreen {
    fn render(&self) -> impl IntoElement {
        let mut cfg = use_state(Config::bundled);
        let mut sha = use_state(|| None::<String>);
        let mut status = use_state(|| "Local bundled config. Load from GitHub before publishing.".to_string());
        let mut version = use_state(|| Config::bundled().version);
        let mut announcement_title = use_state(String::new);
        let mut announcement_message = use_state(String::new);
        let mut note_version = use_state(String::new);
        let mut note_tag = use_state(String::new);
        let mut note_body = use_state(String::new);
        let search = use_state(String::new);
        let mut selected = use_state(|| None::<usize>);
        let mut busy = use_state(|| false);
        let snapshot = cfg.read().clone();
        let public = snapshot.cosmetics_public;
        let msg = status.read().clone();
        let busy_value = *busy.read();
        let query = search.read().trim().to_lowercase();
        let count = snapshot.changelogs.len();
        let cards = snapshot.changelogs.iter().enumerate().filter(|(_, note)| {
            query.is_empty() || note.version.to_lowercase().contains(&query)
                || note.tag.to_lowercase().contains(&query) || note.body.to_lowercase().contains(&query)
        }).map(|(index, note)| {
            let note = note.clone();
            rect().vertical().spacing(6.).padding(Gaps::new_all(8.))
                .child(label().text(format!("{}  {}", note.version, note.tag)).color(Color::WHITE).width(Size::fill()))
                .child(label().text(note.body.clone()).color(Color::from_af32rgb(0.8, 242, 244, 248)).width(Size::fill()))
                .child(rect().horizontal().spacing(8.)
                .child(button("Up", move |_| {
                    let mut next = cfg.peek().clone();
                    if index > 0 && index < next.changelogs.len() {
                        next.changelogs.swap(index, index - 1); cfg.set(next); selected.set(None);
                        status.set("Changelog reordered locally.".into());
                    }
                }))
                .child(button("Down", move |_| {
                    let mut next = cfg.peek().clone();
                    if index + 1 < count && index + 1 < next.changelogs.len() {
                        next.changelogs.swap(index, index + 1); cfg.set(next); selected.set(None);
                        status.set("Changelog reordered locally.".into());
                    }
                }))
                .child(button("Edit", move |_| {
                    selected.set(Some(index)); note_version.set(note.version.clone());
                    note_tag.set(note.tag.clone()); note_body.set(note.body.clone());
                }))
                .child(button("Delete", move |_| {
                    let mut next = cfg.peek().clone();
                    if index < next.changelogs.len() { next.changelogs.remove(index); cfg.set(next); }
                    selected.set(None); status.set("Changelog deleted locally. Publish to apply.".into());
                })))
        }).collect::<Vec<_>>();
        ScrollView::new().width(Size::fill()).height(Size::fill())
            .child(rect().vertical().width(Size::fill()).padding(Gaps::new_all(24.)).spacing(12.)
                .background(Color::from_af32rgb(1., 18, 18, 22))
                .child(label().text("Murgi Admin Panel").font_size(27.).font_weight(FontWeight::BOLD).color(Color::WHITE))
                .child(label().text("Public configuration • changes are local until published").color(Color::WHITE))
                .child(label().text(msg).color(Color::WHITE))
                .child(rect().horizontal().spacing(8.)
                    .child(button("Load from GitHub", move |_| {
                        if *busy.peek() { return; } busy.set(true);
                        status.set("Loading GitHub configuration...".into());
                        spawn(async move {
                            let result = tokio::task::spawn_blocking(config::pull).await;
                            match result {
                                Ok(Ok((value, revision))) => {
                                    version.set(value.version.clone());
                                    let a = value.announcement.clone();
                                    announcement_title.set(a.as_ref().map(|a| a.title.clone()).unwrap_or_default());
                                    announcement_message.set(a.map(|a| a.message).unwrap_or_default());
                                    cfg.set(value); sha.set(Some(revision)); selected.set(None);
                                    status.set("Loaded from main. Local edits were replaced.".into());
                                }
                                _ => status.set("Could not load GitHub config. Check gh authentication and access.".into()),
                            }
                            busy.set(false);
                        });
                    }))
                    .child(button("Export JSON", move |_| {
                        let current = cfg.peek().clone();
                        spawn(async move {
                            let data = match current.encode() { Ok(x) => x, Err(e) => { status.set(e); return; } };
                            let Some(file) = rfd::AsyncFileDialog::new().set_file_name("murgi_global_config.json").save_file().await else { return };
                            match tokio::fs::write(file.path(), data).await {
                                Ok(()) => status.set("JSON exported.".into()), Err(_) => status.set("Export failed.".into())
                            }
                        });
                    }))
                    .child(button("Publish to GitHub", move |_| {
                        if *busy.peek() { return; }
                        let current = cfg.peek().clone(); let revision = sha.peek().clone();
                        let Some(revision) = revision else { status.set("Load from GitHub first to establish the revision.".into()); return; };
                        if let Err(e) = current.encode() { status.set(e); return; }
                        busy.set(true); status.set("Publishing...".into());
                        spawn(async move {
                            let result = tokio::task::spawn_blocking(move || config::push(&current, &revision)).await;
                            match result {
                                Ok(Ok(())) => { sha.set(None); status.set("Published. Reload from GitHub before publishing again.".into()); }
                                Ok(Err(e)) => status.set(e),
                                Err(_) => status.set("Publishing failed.".into()),
                            }
                            busy.set(false);
                        });
                    })))
                .child(label().text(if busy_value { "Working..." } else { "Version and announcement" }).font_size(19.).color(Color::WHITE))
                .child(field(version, "Version"))
                .child(field(announcement_title, "Announcement title (optional)"))
                .child(field(announcement_message, "Announcement message (optional)").multiline(true).height(Size::px(80.)))
                .child(rect().horizontal().spacing(8.)
                    .child(button("Apply fields", move |_| {
                        let mut next = cfg.peek().clone();
                        next.version = version.peek().clone();
                        let title = announcement_title.peek().clone(); let message = announcement_message.peek().clone();
                        next.announcement = if title.is_empty() && message.is_empty() { None } else { Some(Announcement { title, message }) };
                        match next.encode() { Ok(_) => { cfg.set(next); status.set("Fields applied locally.".into()); }, Err(e) => status.set(e) }
                    }))
                    .child(button(if public { "Wardrobe: public" } else { "Wardrobe: locked" }, move |_| {
                        let mut next = cfg.peek().clone(); next.cosmetics_public = !next.cosmetics_public;
                        cfg.set(next); status.set("Wardrobe setting changed locally.".into());
                    })))
                .child(label().text("Changelogs").font_size(19.).color(Color::WHITE))
                .child(field(search, "Search changelogs"))
                .children(cards)
                .child(field(note_version, "Changelog version"))
                .child(field(note_tag, "Tag"))
                .child(field(note_body, "Changelog text").multiline(true).height(Size::px(110.)))
                .child(rect().horizontal().spacing(8.)
                    .child(button("Save changelog", move |_| {
                        let mut next = cfg.peek().clone();
                        let note = ReleaseNote { version: note_version.peek().clone(), tag: note_tag.peek().clone(), body: note_body.peek().clone() };
                        let index = *selected.peek();
                        if let Some(i) = index { if i < next.changelogs.len() { next.changelogs[i] = note; } else { return; } }
                        else { next.changelogs.insert(0, note); }
                        match next.encode() {
                            Ok(_) => { cfg.set(next); selected.set(None); note_version.set(String::new()); note_tag.set(String::new()); note_body.set(String::new()); status.set("Changelog saved locally.".into()); }
                            Err(e) => status.set(e),
                        }
                    }))
                    .child(button("New changelog", move |_| { selected.set(None); note_version.set(String::new()); note_tag.set(String::new()); note_body.set(String::new()); }))))
    }
}
fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("runtime");
    let _guard = rt.enter();
    launch(LaunchConfig::new().with_window(WindowConfig::new_app(AdminApp)
        .with_title("Murgi Admin Panel").with_size(940., 760.).with_min_size(640., 480.)
        .with_decorations(true).with_background(Color::from_af32rgb(1., 18, 18, 22))));
}
