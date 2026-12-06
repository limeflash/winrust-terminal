use warpui::assets::asset_cache::AssetSource;
use warpui::elements::{
    Align, CacheOption, ConstrainedBox, Container, CrossAxisAlignment, Element, Flex, Image,
    MainAxisAlignment, MouseStateHandle, ParentElement, Wrap,
};
use warpui::fonts::Weight;
use warpui::ui_components::components::{UiComponent, UiComponentStyles};
use warpui::{AppContext, Entity, TypedActionView, View, ViewContext, ViewHandle};

use super::SettingsSection;
use super::settings_page::{
    MatchData, PageType, SettingsPageEvent, SettingsPageMeta, SettingsPageViewHandle,
    SettingsWidget,
};
use crate::appearance::Appearance;
use crate::workspace::WorkspaceAction;

/// The release this build came from (`v0.1.0`), or `dev-<commit>` for a branch build; CI sets it. Warp's own GIT_RELEASE_TAG
/// is left unset: Warp keys server-side things (its remote-server downloads among them) off it.
fn version() -> &'static str {
    match option_env!("WINRUST_TERMINAL_VERSION") {
        Some(v) if v.starts_with("dev-") => &v[..v.len().min(11)],
        Some(v) if !v.is_empty() => v,
        _ => "dev",
    }
}

pub struct AboutPageView {
    page: PageType<Self>,
}

impl AboutPageView {
    pub fn new(_ctx: &mut ViewContext<AboutPageView>) -> Self {
        AboutPageView {
            page: PageType::new_monolith(AboutPageWidget::default(), None, false),
        }
    }
}

impl Entity for AboutPageView {
    type Event = SettingsPageEvent;
}
impl TypedActionView for AboutPageView {
    type Action = ();
}

impl View for AboutPageView {
    fn ui_name() -> &'static str {
        "AboutPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

#[derive(Default)]
struct AboutPageWidget {
    copy_version_button_mouse_state: MouseStateHandle,
}

impl SettingsWidget for AboutPageWidget {
    type View = AboutPageView;

    fn search_terms(&self) -> &str {
        "about winrust terminal warp version license"
    }

    fn render(
        &self,
        _view: &AboutPageView,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let ui_builder = appearance.ui_builder();
        let dim = theme.sub_text_color(theme.background()).into_solid();
        let version = version();

        let title = ui_builder
            .span("WinRust Terminal".to_string())
            .with_style(UiComponentStyles {
                font_size: Some(22.),
                font_weight: Some(Weight::Bold),
                ..Default::default()
            })
            .build()
            .with_margin_top(18.)
            .finish();

        let version_text = ui_builder
            .span(version.to_string())
            .with_style(UiComponentStyles {
                font_color: Some(dim),
                ..Default::default()
            })
            .build()
            .with_margin_top(10.)
            .finish();

        let copy_version_icon = appearance
            .ui_builder()
            .copy_button(16., self.copy_version_button_mouse_state.clone())
            .build()
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(WorkspaceAction::CopyVersion(version));
            })
            .finish();

        let version_row = Wrap::row()
            .with_main_axis_alignment(MainAxisAlignment::Center)
            .with_children([
                version_text,
                Container::new(copy_version_icon)
                    .with_margin_top(10.)
                    .with_padding_left(6.)
                    .finish(),
            ]);

        let line = |text: &str, top: f32| {
            ui_builder
                .span(text.to_string())
                .with_style(UiComponentStyles {
                    font_color: Some(dim),
                    ..Default::default()
                })
                .build()
                .with_margin_top(top)
                .finish()
        };

        Align::new(
            Flex::column()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    ConstrainedBox::new(
                        Image::new(
                            AssetSource::Bundled {
                                path: "bundled/svg/winrust-terminal-logo.svg",
                            },
                            CacheOption::BySize,
                        )
                        .finish(),
                    )
                    .with_max_height(72.)
                    .with_max_width(72.)
                    .finish(),
                )
                .with_child(title)
                .with_child(version_row.finish())
                .with_child(line("The terminal of WinRust RE. No account, no cloud: nothing leaves this PC.", 18.))
                .with_child(line("Built on Warp's open-source client · AGPL-3.0 (warpui: MIT)", 6.))
                .with_child(line("github.com/limeflash/winrust-terminal", 6.))
                .finish(),
        )
        .finish()
    }
}

impl SettingsPageMeta for AboutPageView {
    fn section() -> SettingsSection {
        SettingsSection::About
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn update_filter(&mut self, query: &str, ctx: &mut ViewContext<Self>) -> MatchData {
        self.page.update_filter(query, ctx)
    }

    fn scroll_to_widget(&mut self, widget_id: &'static str) {
        self.page.scroll_to_widget(widget_id)
    }

    fn clear_highlighted_widget(&mut self) {
        self.page.clear_highlighted_widget();
    }
}

impl From<ViewHandle<AboutPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<AboutPageView>) -> Self {
        SettingsPageViewHandle::About(view_handle)
    }
}
