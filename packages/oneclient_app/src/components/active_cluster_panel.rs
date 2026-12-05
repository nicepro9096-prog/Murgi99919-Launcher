use freya::animation::*;
use freya::prelude::*;
use freya::router::RouterContext;

use crate::components::{Button, Icon, IconType};
use oneclient_common::parse_mc_version;
use oneclient_core::clusters::ClusterKind;

use crate::hooks::{
    ClusterAction, mutation_is_running, settled_or_loading, use_active_cluster_id, use_cluster_mutation,
    use_clusters, use_dispatch, use_game_snapshot, use_launcher, use_settings_snapshot, use_version_metadata,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::utils::sort_clusters_for_home;
use crate::view::app::{launch_button_state, launch_syncing, shared_dir_taken};

#[derive(PartialEq)]
pub struct ActiveClusterPanel;

impl Component for ActiveClusterPanel {
    fn render(&self) -> impl IntoElement {
        let clusters_query = use_clusters();
        let mut active_id = use_active_cluster_id();
        let dispatch = use_dispatch();
        let game = use_game_snapshot();
        let launcher = use_launcher();
        let settings = use_settings_snapshot();
        let fps_boost = settings.settings.fps_boost;
        let verify = use_cluster_mutation();
        let verifying = mutation_is_running(&verify);

        let clusters = settled_or_loading(&clusters_query).unwrap_or_default();

        let sorted = sort_clusters_for_home(clusters);

        if active_id.read().is_none()
            && let Some(first) = sorted.first()
        {
            *active_id.write() = Some(first.id);
        }

        let active = active_id
            .read()
            .and_then(|id| sorted.iter().find(|c| c.id == id).cloned())
            .or_else(|| sorted.first().cloned());

        let dep = active.as_ref().map(|c| c.id);
        let intro = use_animation_with_dependencies(&dep, |conf, _| {
            conf.on_creation(OnCreation::Run);
            conf.on_change(OnChange::Rerun);
            AnimNum::new(0., 1.)
                .time(440)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let p = intro.get().value();
        let slide_x = (p - 1.0) * 48.0;

        let parsed = active
            .as_ref()
            .and_then(|c| parse_mc_version(&c.mc_version));
        let metadata = use_version_metadata(
            parsed.as_ref().map(|p| p.major),
            parsed.and_then(|p| p.key()),
            active.as_ref().map(|c| c.mc_loader),
        );

        let Some(cluster) = active else {
            return rect()
                .vertical()
                .width(Size::fill())
                .main_align(Alignment::Center)
                .child(
                    label()
                        .text(t("oneclient.components.active_cluster_panel.empty"))
                        .font_size(text_size(24.))
                        .color(colors::on_art_secondary()),
                );
        };

        let version = cluster.default_name();
        let (title, subtitle) = if cluster.user_created && cluster.kind != ClusterKind::OneClient {
            (cluster.name.clone(), version)
        } else {
            let mut parts = vec!["Murgi Client".to_string()];
            let title = if cluster.has_own_name() {
                parts.push(version);
                cluster.name.clone()
            } else {
                version
            };
            parts.extend(metadata.map(|m| m.name.clone()));
            (title, parts.join(" · "))
        };
        let cluster_id = cluster.id;
        let syncing = launch_syncing(&launcher, cluster.uses_bundles());
        let shared_dir_taken = shared_dir_taken(&game, &sorted, cluster_id);

        rect()
            .horizontal()
            .content(Content::Flex)
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(12.)
            .offset_x(slide_x)
            .opacity(p)
            .child(
                rect().vertical().width(Size::flex(1.)).spacing(3.)
                    .child(label().text(title).width(Size::fill()).max_lines(1)
                        .text_overflow(TextOverflow::Ellipsis)
                        .font_size(text_size(24.)).font_weight(FontWeight::BOLD)
                        .color(Color::WHITE))
                    .child(label().text(subtitle).width(Size::fill()).max_lines(1)
                        .text_overflow(TextOverflow::Ellipsis)
                        .font_size(text_size(13.)).color(Color::from_af32rgb(0.75, 242, 244, 248)))
            )
            .child(Button::new().ghost().icon().foreground(Color::WHITE)
                .tooltip(t("oneclient.layout.cluster.tab.logs"))
                .on_press(move |_| { let _ = RouterContext::get().push(Route::ClusterLogs { cluster_id }); })
                .child(Icon::new(IconType::Terminal).size(20.)))
            .child(cluster_settings_button(cluster_id))
            .maybe_child((!cluster.is_isolated()).then(|| {
                let boost_dispatch = dispatch.clone();
                Button::new().secondary().small()
                    .tooltip(t("oneclient.components.active_cluster_panel.fps_boost_hint"))
                    .on_press(move |_| boost_dispatch.edit_settings(|settings| settings.fps_boost = !fps_boost))
                    .text(if fps_boost { t("oneclient.components.active_cluster_panel.fps_boost_on") }
                        else { t("oneclient.components.active_cluster_panel.fps_boost_off") })
                    .into_element()
            }))
            .child(Button::new().ghost().icon().foreground(Color::WHITE)
                .tooltip(t("oneclient.cluster.settings.verify.title"))
                .enabled(!verifying && !game.is_active(cluster_id) && !game.is_checking_updates(cluster_id))
                .on_press(move |_| verify.mutate(ClusterAction::VerifyFiles { cluster_id }))
                .child(Icon::new(IconType::ClipboardCheck).size(20.)))
            .child(launch_button(cluster_id, dispatch,
                launch_button_state(&game, cluster_id, syncing, shared_dir_taken)))
    }
}

fn launch_button(
    cluster_id: i64,
    dispatch: crate::Actions,
    state: (&'static str, bool),
) -> impl IntoElement {
    let (label, enabled) = state;
    Button::new()
        .murgi_red()
        .large()
        .font_size(text_size(16.))
        .font_weight(FontWeight::from(450))
        .enabled(enabled)
        .padding(Gaps::new_symmetric(8., 24.))
        .on_press(move |_| {
            if enabled {
                dispatch.launch_cluster(cluster_id);
            }
        })
        .text(label)
}

fn cluster_settings_button(cluster_id: i64) -> impl IntoElement {
    Button::new()
        .ghost()
        .icon()
        .foreground(Color::WHITE)
        .tooltip(t("oneclient.components.active_cluster_panel.settings"))
        .on_press(move |_| {
            let _ = RouterContext::get().push(Route::ClusterSettings { cluster_id });
        })
        .child(Icon::new(IconType::Settings04).size(20.))
}
