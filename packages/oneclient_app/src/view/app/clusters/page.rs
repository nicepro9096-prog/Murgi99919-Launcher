use std::path::PathBuf;

use freya::prelude::*;
use freya::router::RouterContext;
use oneclient_common::parse_mc_version;
use oneclient_core::clusters::Cluster;
use oneclient_core::settings::ViewLayout;

use crate::components::ClusterMenuTarget;
use crate::components::{
    Button, FilterMenu, FilterOption, Icon, IconType, InstanceRow, ScrollArea, Segment,
    SegmentedControl, TabBar, TabItem, TextInput, VersionCard, open_folder_button,
};
use crate::hooks::{
    settled_or_loading, use_active_cluster_id, use_clusters, use_dispatch, use_game_snapshot,
    use_launcher, use_view_state,
};
use crate::i18n::{t, tf};
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::{
    border_all_color, fixed_grid, grid_columns_for_width, window_logical_size,
};
use crate::utils::{
    ClusterGroups, GridSelection, ReleaseLine, default_line, default_loader, default_version_key,
    resolve_cluster, sort_clusters_for_home, split_clusters,
};
use crate::view::app::clusters::CreateInstanceModal;
use crate::view::app::{launch_button_state, launch_syncing, use_shared_dir_taken};

const PAGE_PADDING: Gaps = Gaps::new(12., 28., 28., 28.);
const COLUMN_GAP_PX: f32 = 24.;
const CARD_GAP_PX: f32 = 10.;
const ROW_GAP_PX: f32 = 8.;
const CARD_HEIGHT_PX: f32 = 150.;
const ROW_HEIGHT_PX: f32 = 56.;
const MAX_CARD_WIDTH_PX: f32 = 300.;
const MAX_ROW_WIDTH_PX: f32 = 480.;
const INLINE_SEARCH_MIN_PX: f32 = 700.;
const SEARCH_WIDTH_PX: f32 = 220.;
const TOOLBAR_HEIGHT_PX: f32 = 44.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Filter {
    All,
    OneClient,
    Custom,
    Modpacks,
}

impl Filter {
    pub(crate) const ALL: [Filter; 4] = [
        Filter::All,
        Filter::OneClient,
        Filter::Custom,
        Filter::Modpacks,
    ];

    pub(crate) fn shows(self, section: Filter) -> bool {
        self == Filter::All || self == section
    }

    pub(crate) fn of(cluster: &Cluster) -> Self {
        if !cluster.is_isolated() {
            Filter::OneClient
        } else if cluster.linked_modpack_hash.is_some() {
            Filter::Modpacks
        } else {
            Filter::Custom
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Filter::All => t("oneclient.clusters.page.filter.all"),
            Filter::OneClient => "Murgi Client",
            Filter::Custom => t("oneclient.clusters.page.filter.custom"),
            Filter::Modpacks => t("oneclient.clusters.page.filter.modpacks"),
        }
    }
}

pub(crate) fn cluster_matches(cluster: &Cluster, loaders: &[String], needle: &str) -> bool {
    (loaders.is_empty() || loaders.contains(&cluster.mc_loader.to_string()))
        && (needle.is_empty()
            || format!(
                "{} {} {}",
                cluster.name, cluster.mc_version, cluster.mc_loader
            )
            .to_lowercase()
            .contains(needle))
}

pub(crate) fn loader_options(clusters: &[Cluster]) -> Vec<String> {
    let mut loaders: Vec<String> = clusters.iter().map(|c| c.mc_loader.to_string()).collect();
    loaders.sort();
    loaders.dedup();
    loaders
}

pub(crate) fn recent_line_heads(groups: &ClusterGroups) -> Vec<Cluster> {
    sort_clusters_for_home(
        groups
            .values()
            .rev()
            .filter_map(|g| sort_clusters_for_home(g.clone()).into_iter().next())
            .collect(),
    )
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sort {
    RecentFirst,
    OldestFirst,
    NameAsc,
    NameDesc,
}

impl Sort {
    const ALL: [Sort; 4] = [
        Sort::RecentFirst,
        Sort::OldestFirst,
        Sort::NameAsc,
        Sort::NameDesc,
    ];

    fn label(self) -> &'static str {
        match self {
            Sort::RecentFirst => t("oneclient.clusters.page.sort.recent"),
            Sort::OldestFirst => t("oneclient.clusters.page.sort.oldest"),
            Sort::NameAsc => t("oneclient.clusters.page.sort.name_asc"),
            Sort::NameDesc => t("oneclient.clusters.page.sort.name_desc"),
        }
    }
}

#[derive(PartialEq)]
pub struct Clusters;

impl Component for Clusters {
    fn render(&self) -> impl IntoElement {
        let clusters_query = use_clusters();
        let active_id = use_active_cluster_id();
        let show_create = use_state(|| false);
        let mut selected = use_state(|| None::<GridSelection>);
        let mut selected_cluster = use_state(|| None::<i64>);
        let mut filter = use_state(|| Filter::All);
        let query = use_state(String::new);
        let loaders = use_state(Vec::<String>::new);
        let sort = use_state(|| Sort::RecentFirst);
        let layout = use_view_state("clusters").layout;
        let mut body_width =
            use_state(|| window_logical_size().width - PAGE_PADDING.left() - PAGE_PADDING.right());

        let clusters = settled_or_loading(&clusters_query).unwrap_or_default();

        let (groups, instances) = split_clusters(&clusters);
        // Newest version first
        let lines: Vec<ReleaseLine> = groups.keys().rev().copied().collect();

        if lines.is_empty() && instances.is_empty() {
            return rect()
                .vertical()
                .width(Size::fill())
                .height(Size::fill())
                .overflow(Overflow::Clip)
                .padding(PAGE_PADDING)
                .spacing(24.)
                .child(page_header(show_create))
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .main_align(Alignment::Center)
                        .child(
                            label()
                                .text(t("oneclient.clusters.page.syncing"))
                                .font_size(text_size(16.))
                                .color(colors::fg_secondary()),
                        ),
                )
                .maybe_child(create_modal(show_create));
        }

        let active_cluster = active_id
            .read()
            .and_then(|id| clusters.iter().find(|c| c.id == id).cloned());

        let fallback = || {
            lines
                .first()
                .copied()
                .map(GridSelection::Line)
                .or_else(|| instances.first().map(|c| GridSelection::Instance(c.id)))
        };

        if selected.read().is_none() {
            *selected.write() = match active_cluster.as_ref() {
                Some(cluster) if cluster.is_isolated() => Some(GridSelection::Instance(cluster.id)),
                other => default_line(&groups, other.cloned())
                    .map(GridSelection::Line)
                    .or_else(fallback),
            };
        }

        let current = (*selected.read())
            .filter(|sel| match sel {
                GridSelection::Line(line) => groups.contains_key(line),
                GridSelection::Instance(id) => instances.iter().any(|c| c.id == *id),
            })
            .or_else(fallback);

        if *selected.read() != current {
            *selected.write() = current;
        }

        let line = match current {
            Some(GridSelection::Line(line)) => Some(line),
            _ => None,
        };

        let clusters_for_line = line
            .and_then(|line| groups.get(&line).cloned())
            .unwrap_or_default();

        if line.is_some() && selected_cluster.read().is_none() {
            *selected_cluster.write() =
                default_line_cluster(&clusters_for_line, active_cluster.as_ref());
        }

        let cluster = selected_cluster
            .read()
            .and_then(|id| clusters_for_line.iter().find(|c| c.id == id).cloned())
            .or_else(|| clusters_for_line.first().cloned());

        let instance = match current {
            Some(GridSelection::Instance(id)) => instances.iter().find(|c| c.id == id).cloned(),
            _ => None,
        };

        let (packs, custom): (Vec<&Cluster>, Vec<&Cluster>) = instances
            .iter()
            .partition(|c| c.linked_modpack_hash.is_some());

        let body_w = *body_width.read();
        let grid = *layout.read() == ViewLayout::Grid;
        let (columns, item_height, gap) = if grid {
            (
                grid_columns_for_width(body_w, MAX_CARD_WIDTH_PX, CARD_GAP_PX),
                CARD_HEIGHT_PX,
                CARD_GAP_PX,
            )
        } else {
            (
                grid_columns_for_width(body_w, MAX_ROW_WIDTH_PX, ROW_GAP_PX),
                ROW_HEIGHT_PX,
                ROW_GAP_PX,
            )
        };
        let inline_search = body_w >= INLINE_SEARCH_MIN_PX;

        let active_filter = *filter.read();
        let needle = query.read().trim().to_lowercase();
        let picked_loaders = loaders.read().clone();
        let matches = |c: &Cluster| cluster_matches(c, &picked_loaders, &needle);
        let sort_by = *sort.read();

        let line_heads = recent_line_heads(&groups);
        let shown_lines: Vec<ReleaseLine> =
            shown(&line_heads.iter().collect::<Vec<_>>(), sort_by, |c| {
                active_filter.shows(Filter::OneClient)
                    && ReleaseLine::for_cluster(c).is_some_and(|l| groups[&l].iter().any(matches))
            })
            .into_iter()
            .filter_map(ReleaseLine::for_cluster)
            .collect();
        let shown_custom = shown(&custom, sort_by, |c| {
            active_filter.shows(Filter::Custom) && matches(c)
        });
        let shown_packs = shown(&packs, sort_by, |c| {
            active_filter.shows(Filter::Modpacks) && matches(c)
        });

        let available_loaders = loader_options(&clusters);
        let filters = rect()
            .horizontal()
            .spacing(8.)
            .child(filter_menu(&available_loaders, loaders, sort))
            .child(layout_toggle(layout))
            .into_element();
        let nothing_shown =
            shown_lines.is_empty() && shown_custom.is_empty() && shown_packs.is_empty();

        let tabs = Filter::ALL.map(|value| {
            TabItem::new(value.label(), active_filter == value).on_press(move |_| filter.set(value))
        });

        let active_cluster = clusters
            .iter()
            .find(|c| Some(c.id) == *active_id.read())
            .cloned();
        let line_cards: Vec<Element> = shown_lines
            .iter()
            .map(|&line| {
                let list = &groups[&line];
                let item = GridSelection::Line(line);
                let is_selected = current == Some(item);
                let picked = cluster
                    .as_ref()
                    .filter(|c| is_selected && list.iter().any(|listed| listed.id == c.id));
                let line_menu = match list.as_slice() {
                    [only] => Some(ClusterMenuTarget::for_cluster(only, true)),
                    _ => picked
                        .map(|c| c.id)
                        .or_else(|| default_line_cluster(list, active_cluster.as_ref()))
                        .and_then(|id| list.iter().find(|c| c.id == id))
                        .map(|c| ClusterMenuTarget::for_cluster(c, false)),
                };
                let caption = match (is_selected, &cluster, list.as_slice()) {
                    (true, Some(c), _) | (_, _, [c]) => cluster_caption(c),
                    _ => tf("oneclient.clusters.page.instance_count", &[&list.len()]),
                };
                let on_press = move |_| {
                    selected.set(Some(item));
                    selected_cluster.set(None);
                };
                if grid {
                    VersionCard::new(line, list, caption, is_selected, on_press)
                        .menu(line_menu)
                        .into_element()
                } else {
                    InstanceRow::for_line(line, list, caption, is_selected, on_press)
                        .menu(line_menu)
                        .into_element()
                }
            })
            .collect();

        let instance_rows = |list: &[&Cluster]| -> Vec<Element> {
            list.iter()
                .map(|c| {
                    let item = GridSelection::Instance(c.id);
                    let is_selected = current == Some(item);
                    let on_press = move |_| selected.set(Some(item));
                    let menu = Some(ClusterMenuTarget::for_cluster(c, true));
                    if grid {
                        VersionCard::for_instance(c, is_selected, on_press)
                            .menu(menu)
                            .into_element()
                    } else {
                        InstanceRow::new(c, is_selected, on_press)
                            .menu(menu)
                            .into_element()
                    }
                })
                .collect()
        };

        // The selected version drives the floating bottom action bar
        let bar = match (instance.as_ref(), cluster.as_ref()) {
            (Some(inst), _) => Some(LaunchBar {
                cluster_id: inst.id,
                title: inst.name.clone(),
                subtitle: cluster_caption(inst),
                type_label: if inst.linked_modpack_hash.is_some() {
                    t("oneclient.clusters.page.type.modpack")
                } else {
                    t("oneclient.clusters.page.type.custom")
                },
                folder: inst.dir().ok(),
                uses_bundles: inst.uses_bundles(),
            }),
            (None, Some(target)) => Some(LaunchBar {
                cluster_id: target.id,
                title: target.name.clone(),
                subtitle: cluster_caption(target),
                type_label: "Murgi Client",
                folder: target.dir().ok(),
                uses_bundles: target.uses_bundles(),
            }),
            (None, None) => None,
        };

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .overflow(Overflow::Clip)
            .padding(PAGE_PADDING)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::fill())
                    .content(Content::Flex)
                    .spacing(COLUMN_GAP_PX)
                    .on_sized(move |event: Event<SizedEventData>| {
                        let width = event.data().area.width();
                        if (width - *body_width.peek()).abs() > 0.5 {
                            *body_width.write() = width;
                        }
                    })
                    .child(
                        rect()
                            .vertical()
                            .width(Size::flex(1.0))
                            .height(Size::fill())
                            .content(Content::Flex)
                            .spacing(18.)
                            .child(page_header(show_create))
                            .child(toolbar(tabs, query, inline_search.then(|| filters.clone())))
                            .maybe_child((!inline_search).then(|| {
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .content(Content::Flex)
                                    .spacing(8.)
                                    .child(search_input(query, Size::flex(1.)))
                                    .child(filters)
                                    .into_element()
                            }))
                            .child(
                                ScrollArea::new()
                                    .width(Size::fill())
                                    .height(Size::flex(1.0))
                                    .scrollbar_gutter(true)
                                    .spacing(22.)
                                    .append_children((!shown_lines.is_empty()).then(|| {
                                        section(
                                            "Murgi Client",
                                            t("oneclient.clusters.page.section.oneclient"),
                                            fixed_grid(line_cards, columns, item_height, gap),
                                        )
                                    }))
                                    .append_children(
                                        [
                                            (
                                                t("oneclient.clusters.page.section.custom"),
                                                t("oneclient.clusters.page.section.custom_caption"),
                                                &shown_custom,
                                            ),
                                            (
                                                t("oneclient.clusters.page.section.modpacks"),
                                                t("oneclient.clusters.page.section.modpacks_caption"),
                                                &shown_packs,
                                            ),
                                        ]
                                        .into_iter()
                                        .filter(|(_, _, list)| !list.is_empty())
                                        .map(
                                            |(title, caption, list)| {
                                                section(
                                                    title,
                                                    caption,
                                                    fixed_grid(
                                                        instance_rows(list),
                                                        columns,
                                                        item_height,
                                                        gap,
                                                    ),
                                                )
                                            },
                                        ),
                                    )
                                    .append_children(nothing_shown.then(|| {
                                        label()
                                            .text(t("oneclient.clusters.page.no_matches"))
                                            .font_size(text_size(13.))
                                            .color(colors::fg_secondary())
                                            .into_element()
                                    })),
                            )
                            .maybe_child(bar.map(|bar| bar.into_element())),
                    )
            )
            .maybe_child(create_modal(show_create))
    }
}

fn create_modal(mut show_create: State<bool>) -> Option<Element> {
    show_create
        .read()
        .then(|| CreateInstanceModal::new(move |()| show_create.set(false)).into_element())
}

pub(crate) fn shown<'a>(
    list: &[&'a Cluster],
    sort: Sort,
    keep: impl Fn(&Cluster) -> bool,
) -> Vec<&'a Cluster> {
    let mut list: Vec<&Cluster> = list.iter().copied().filter(|c| keep(c)).collect();
    match sort {
        Sort::RecentFirst => {}
        Sort::OldestFirst => list.reverse(),
        Sort::NameAsc => list.sort_by_key(|c| c.name.to_lowercase()),
        Sort::NameDesc => list.sort_by_key(|c| std::cmp::Reverse(c.name.to_lowercase())),
    }
    list
}

fn cluster_caption(cluster: &Cluster) -> String {
    format!("{} \u{b7} {}", cluster.mc_version, cluster.mc_loader)
}

fn default_line_cluster(clusters: &[Cluster], active: Option<&Cluster>) -> Option<i64> {
    if let Some(active) = active.filter(|a| clusters.iter().any(|c| c.id == a.id)) {
        return Some(active.id);
    }
    let preferred_key = active
        .and_then(|c| parse_mc_version(&c.mc_version))
        .and_then(|p| p.key());
    resolve_cluster(
        clusters,
        default_version_key(clusters, preferred_key),
        default_loader(clusters, active.map(|c| c.mc_loader)),
    )
    .map(|c| c.id)
}

fn bottom_border() -> Border {
    Border::new()
        .fill(colors::component_border())
        .width(BorderWidth {
            top: 0.,
            right: 0.,
            bottom: 1.,
            left: 0.,
        })
}

fn section(title: &str, caption: &str, grid: Element) -> Element {
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(10.)
        .child(section_header(title, caption))
        .child(grid)
        .into_element()
}

pub(crate) fn section_header(title: &str, caption: &str) -> Element {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(10.)
        .child(
            label()
                .text(title.to_string())
                .font_size(text_size(14.))
                .font_weight(FontWeight::MEDIUM)
                .color(colors::fg_primary()),
        )
        .child(
            label()
                .text(caption.to_string())
                .font_size(text_size(12.))
                .color(colors::fg_secondary()),
        )
        .into_element()
}

pub(crate) fn toolbar(
    tabs: impl IntoIterator<Item = TabItem>,
    query: State<String>,
    inline_filters: Option<Element>,
) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .height(Size::px(TOOLBAR_HEIGHT_PX))
        .cross_align(Alignment::Center)
        .content(Content::Flex)
        .border(bottom_border())
        .child(
            TabBar::new()
                .width(Size::auto())
                .height(Size::fill())
                .spacing(24.)
                .font_size(text_size(14.))
                .tabs(tabs),
        )
        .child(rect().width(Size::flex(1.0)))
        .maybe_child(inline_filters.map(|filters| {
            rect()
                .horizontal()
                .spacing(8.)
                .child(search_input(query, Size::px(SEARCH_WIDTH_PX)))
                .child(filters)
                .into_element()
        }))
}

pub(crate) fn filter_menu(
    available: &[String],
    mut loaders: State<Vec<String>>,
    mut sort: State<Sort>,
) -> Element {
    let picked = loaders.read().clone();
    let sort_by = *sort.read();

    FilterMenu::new(!picked.is_empty() || sort_by != Sort::RecentFirst)
        .section(
            t("oneclient.clusters.page.sort_by"),
            Sort::ALL.map(|option| {
                FilterOption::new(option.label(), sort_by == option, move |()| {
                    sort.set(option)
                })
            }),
        )
        .section(
            t("oneclient.clusters.page.loader"),
            available.iter().map(|loader| {
                let name = loader.clone();
                FilterOption::new(loader.clone(), picked.contains(loader), move |()| {
                    let mut next = loaders.peek().clone();
                    if next.contains(&name) {
                        next.retain(|l| *l != name);
                    } else {
                        next.push(name.clone());
                    }
                    loaders.set(next);
                })
            }),
        )
        .into_element()
}

fn layout_toggle(layout: State<ViewLayout>) -> Element {
    SegmentedControl::new(layout)
        .height(34.)
        .icon_size(15.)
        .equal_width(34.)
        .segment(Segment::new(ViewLayout::List).icon(IconType::ParagraphWrap))
        .segment(Segment::new(ViewLayout::Grid).icon(IconType::DotsGrid))
        .into_element()
}

pub(crate) fn search_input(query: State<String>, width: Size) -> Element {
    TextInput::new(query)
        .search()
        .clearable()
        .width(width)
        .height(Size::px(34.))
        .placeholder(t("oneclient.clusters.page.search"))
        .leading(
            Icon::new(IconType::SearchMd)
                .size(14.)
                .color(colors::fg_secondary())
                .into_element(),
        )
        .into_element()
}

fn play_button(
    cluster_id: i64,
    dispatch: crate::Actions,
    state: (&'static str, bool),
    width: Size,
) -> impl IntoElement {
    let (label, enabled) = state;
    Button::new()
        .murgi_red()
        .width(width)
        .enabled(enabled)
        .on_press(move |_| {
            if enabled {
                dispatch.launch_cluster(cluster_id);
            }
        })
        .text(label)
}

/// Floating bottom action bar for the selected version: launch plus the
/// instance quick actions, replacing the old right-hand details column
#[derive(Clone, PartialEq)]
struct LaunchBar {
    cluster_id: i64,
    title: String,
    subtitle: String,
    type_label: &'static str,
    folder: Option<PathBuf>,
    uses_bundles: bool,
}

impl Component for LaunchBar {
    fn render(&self) -> impl IntoElement {
        let mut active_id = use_active_cluster_id();
        let dispatch = use_dispatch();
        let game = use_game_snapshot();
        let launcher = use_launcher();

        let cluster_id = self.cluster_id;
        let syncing = launch_syncing(&launcher, self.uses_bundles);
        let shared_dir_taken = use_shared_dir_taken(cluster_id);
        let state = launch_button_state(&game, cluster_id, syncing, shared_dir_taken);

        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(64.))
            .cross_align(Alignment::Center)
            .padding(Gaps::new_symmetric(0., 18.))
            .spacing(12.)
            .corner_radius(rounded(16.))
            .background(Color::from_af32rgb(0.88, 18, 18, 22))
            .border(border_all_color(1., Color::from_af32rgb(0.22, 242, 244, 248)))
            .margin(Gaps::new(12., 0., 0., 0.))
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.))
                    .spacing(2.)
                    .child(
                        label()
                            .text(self.title.clone())
                            .width(Size::fill())
                            .max_lines(1)
                            .text_overflow(TextOverflow::Ellipsis)
                            .font_size(text_size(16.))
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(Color::WHITE),
                    )
                    .child(
                        label()
                            .text(self.subtitle.clone())
                            .width(Size::fill())
                            .max_lines(1)
                            .text_overflow(TextOverflow::Ellipsis)
                            .font_size(text_size(12.))
                            .color(Color::from_af32rgb(0.75, 242, 244, 248)),
                    ),
            )
            .child(
                rect()
                    .padding(Gaps::new_symmetric(5., 10.))
                    .corner_radius(rounded(8.))
                    .background(Color::from_af32rgb(0.66, 11, 16, 19))
                    .child(
                        label()
                            .text(self.type_label.to_string())
                            .font_size(text_size(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .color(colors::on_media()),
                    ),
            )
            .maybe_child(self.folder.clone().map(open_folder_button))
            .child(
                Button::new()
                    .secondary()
                    .icon()
                    .tooltip(t("oneclient.clusters.page.instance_settings"))
                    .on_press(move |_| {
                        *active_id.write() = Some(cluster_id);
                        let _ = RouterContext::get().push(Route::ClusterSettings { cluster_id });
                    })
                    .child(Icon::new(IconType::Settings01).size(16.)),
            )
            .child(play_button(cluster_id, dispatch, state, Size::px(168.)))
    }
}

fn page_header(mut show_create: State<bool>) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .cross_align(Alignment::End)
        .content(Content::Flex)
        .spacing(16.)
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.))
                .spacing(6.)
                .child(
                    label()
                        .text(t("oneclient.clusters.page.title"))
                        .font_size(text_size(32.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(colors::fg_strong()),
                )
                .child(
                    label()
                        .text(t("oneclient.clusters.page.description"))
                        .font_size(text_size(13.))
                        .color(colors::fg_secondary()),
                ),
        )
        .child(
            Button::new()
                .primary()
                .on_press(move |_| show_create.set(true))
                .child(Icon::new(IconType::Plus).size(16.))
                .text(t("oneclient.clusters.page.new_instance")),
        )
}
