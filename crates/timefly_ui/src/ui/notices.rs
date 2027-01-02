//! The navigation overlay (M3 design §6.1, §8 A7, Review Focus 2): "Descending...", the
//! centred reconstruction line and the fallback notice. Navigation decides which show and
//! publishes [`NavigationNotices`]; this module only draws them, so navigation imports no UI.
//! On WebGL it also says why the globe stands still while the ground's shader is prepared.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

use super::TEXT_COLOR;
use crate::navigation::{
    CAPTION_TEXT, FALLBACK_NOTICE_TEXT, NavigationNotices, NavigationSystems, RESUME_CAPTION_TEXT,
    ReconstructionMotion, doing_text, line_phrases,
};
use crate::scene::fonts::FontRole;
use crate::scene::{BuildingConstruction, BuildingConstructionStage};
use crate::terrain::ground_tiles::{GroundWarmUp, GroundWarmUpStage};
use timefly_core::work::Doing;

mod clock;
mod faucet;
mod stage;
mod time_glass;

pub use faucet::{FaucetMaterial, FaucetParams};
pub use time_glass::{
    FACING_LAT_LON, TimeGlassMaterial, TimeGlassMaterialPlugin, TimeGlassParams, drained,
    era_frame, era_params, facing, lat_lon, lower_share, placeholder_cube,
};

/// Spawns the overlay nodes and keeps them in step with [`NavigationNotices`].
pub struct NavNoticeUiPlugin;

impl Plugin for NavNoticeUiPlugin {
    #[tracing::instrument(name = "NavNoticeUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<NavigationNotices>()
            .add_systems(Startup, spawn_notices)
            .add_systems(
                Update,
                (
                    present_notices,
                    present_doing,
                    present_building_notice,
                    stage::make_room,
                    clock::animate,
                    faucet::animate,
                    time_glass::animate,
                )
                    .after(NavigationSystems),
            );
        app.add_plugins(faucet::FaucetMaterialPlugin);
        if !app.is_plugin_added::<TimeGlassMaterialPlugin>() {
            app.add_plugins(TimeGlassMaterialPlugin);
        }
        if app.get_sub_app(bevy::render::RenderApp).is_some() {
            stage::add_stage(app);
            app.add_systems(Update, time_glass::bind_eras.after(time_glass::animate));
        }
    }
}

/// The caption while the ground's shader holds the browser ([`GroundWarmUp`]).
const GROUND_TEXT: &str = "Preparing the ground\u{2026}";
/// Non-blocking status pill shown on WebGL while early region frames install or spawn buildings.
pub const BUILDING_TEXT: &str = "Constructing buildings\u{2026}";
/// Minimum time [`BuildingNotice`] stays up once shown (s), so brief bursts do not flicker.
pub const BUILDING_HOLD_S: f32 = 0.6;
/// Font size of the granular second line below [`BUILDING_TEXT`].
const BUILDING_DETAIL_FONT_PX: f32 = 14.0;

/// The second line below [`GROUND_TEXT`], describing the current phase of [`GroundWarmUp`].
pub const fn ground_detail_text(stage: GroundWarmUpStage) -> &'static str {
    match stage {
        GroundWarmUpStage::Starting => "Starting up\u{2026}",
        GroundWarmUpStage::BuildingPipeline => "Building terrain pipeline\u{2026}",
        GroundWarmUpStage::UploadingTextures => "Uploading terrain textures\u{2026}",
        GroundWarmUpStage::CompilingShader => {
            "Compiling terrain shader\u{2026} (may pause briefly)"
        }
    }
}

/// The second line below [`BUILDING_TEXT`], describing the current phase of
/// [`BuildingConstruction`].
pub fn building_detail_text(stage: BuildingConstructionStage) -> String {
    match stage {
        BuildingConstructionStage::LoadingModels => "Loading building models\u{2026}".to_owned(),
        BuildingConstructionStage::LoadingSurveys { done, total } => {
            counted_detail("Downloading building surveys", done, total)
        }
        BuildingConstructionStage::PlacingTiles { done, total } => {
            counted_detail("Laying out areas", done, total)
        }
        BuildingConstructionStage::InstallingTiles { done, total } => {
            counted_detail("Preparing districts", done, total)
        }
        BuildingConstructionStage::SpawningBuildings { done, total } => {
            counted_detail("Placing nearby buildings", done, total)
        }
        BuildingConstructionStage::PopulatingSkyline { done, total } => {
            counted_detail("Building the skyline", done, total)
        }
    }
}

fn counted_detail(label: &str, done: u32, total: u32) -> String {
    if total > 0 {
        format!("{label}\u{2026} {done}/{total}")
    } else {
        format!("{label}\u{2026}")
    }
}

/// The "Descending..." caption.
#[derive(Component)]
pub struct DescendingCaption;

/// The caption's text: [`CAPTION_TEXT`], or [`RESUME_CAPTION_TEXT`] while a resumed flight
/// descends to its saved place.
#[derive(Component)]
pub struct DescendingCaptionText;

/// The smaller second line under [`DescendingCaptionText`], shown during [`GroundWarmUp`].
#[derive(Component)]
pub struct DescendingCaptionDetail;

/// The centred "Reconstructing the world as it was …" line's node, and its text.
#[derive(Component)]
pub struct ReconstructLine;

#[derive(Component)]
pub enum ReconstructLineText {
    Lead,
    Date,
}

/// The smaller line under the centred one: what the region waited for is at ([`doing_text`]).
/// It holds each step for [`STEP_HOLD_S`], so the quick ones don't flicker past.
#[derive(Component, Default)]
pub struct DoingLine {
    shown: Option<Doing>,
    /// How long the shown step has been up, s.
    up_s: f32,
}

/// The size of the centred lines' text, and of [`DoingLine`]'s under them.
const LINE_FONT_PX: f32 = 24.0;
const DOING_FONT_PX: f32 = 17.0;
/// How long a step stays up before the next takes its place, s.
pub const STEP_HOLD_S: f32 = 0.6;

impl DoingLine {
    /// The line after `dt_s` more with the work at `now`: a new step waits for the shown one's
    /// time, a new percentage doesn't.
    fn advance(&mut self, now: Option<Doing>, dt_s: f32) -> Option<Doing> {
        self.up_s += dt_s;
        let same_step = self.shown.map(|d| d.step) == now.map(|d| d.step);
        if self.shown.is_none() || now.is_none() || self.up_s >= STEP_HOLD_S {
            if !same_step {
                self.up_s = 0.0;
            }
            self.shown = now;
        } else if same_step {
            self.shown = now;
        }
        self.shown
    }
}

/// The "terrain detail unavailable here" notice.
#[derive(Component)]
pub struct FallbackNotice;

/// Non-blocking WebGL pill shown while early region frames construct nearby buildings.
#[derive(Component, Default, Debug)]
pub struct BuildingNotice {
    shown: bool,
    up_s: f32,
    stage: Option<BuildingConstructionStage>,
    stage_up_s: f32,
}

/// The smaller second line under [`BUILDING_TEXT`] showing the current
/// [`BuildingConstructionStage`].
#[derive(Component)]
pub struct BuildingNoticeDetail;

impl BuildingNotice {
    /// Advances the notice by `dt_s` given whether building construction is `active`, its current
    /// `stage`, and whether a higher-priority navigation overlay is `blocked` on top.
    ///
    /// Returns `(shown, detail_stage)`: switches between distinct phases wait for [`STEP_HOLD_S`]
    /// so brief bursts do not flicker, while progress counts within the same phase update at once.
    pub(crate) fn advance(
        &mut self,
        active: bool,
        stage: Option<BuildingConstructionStage>,
        blocked: bool,
        dt_s: f32,
    ) -> (bool, Option<BuildingConstructionStage>) {
        if blocked {
            self.shown = false;
            self.up_s = 0.0;
            self.stage = None;
            self.stage_up_s = 0.0;
            return (false, None);
        }
        let dt = dt_s.max(0.0);
        if active {
            if self.shown {
                self.up_s += dt;
                self.stage_up_s += dt;
            } else {
                self.shown = true;
                self.up_s = 0.0;
                self.stage_up_s = 0.0;
            }
            if let Some(next) = stage {
                let same_phase = self.stage.is_some_and(|cur| cur.same_phase(next));
                if self.stage.is_none() || self.stage_up_s >= STEP_HOLD_S {
                    if !same_phase {
                        self.stage_up_s = 0.0;
                    }
                    self.stage = Some(next);
                } else if same_phase {
                    self.stage = Some(next);
                }
            }
            return (true, self.stage);
        }
        if self.shown {
            self.up_s += dt;
            if self.up_s >= BUILDING_HOLD_S {
                self.shown = false;
                self.up_s = 0.0;
                self.stage = None;
                self.stage_up_s = 0.0;
            }
        }
        (self.shown, self.shown.then_some(self.stage).flatten())
    }
}

/// The backing behind the centred lines: dark and mostly opaque, so the white text reads over
/// white cloud as well as over dark ground (a dark text colour alone would vanish over the
/// night side, the sea and forest).
pub const LINE_BACKING: Color = Color::srgba(0.07, 0.08, 0.11, 0.88);
/// The centred lines' text: full-strength UI white.
pub const LINE_TEXT: Color = TEXT_COLOR;
/// A soft dark edge on the glyphs, for the backing's translucent part.
const LINE_SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// The style of a centred line ("Descending…" and "Reconstructing the world as it was …"):
/// narrative text on a rounded, translucent dark backing.
fn narrative_style(size_px: f32) -> impl Bundle {
    (
        FontRole::Narrative.text_font(size_px),
        TextColor(LINE_TEXT),
        TextShadow {
            offset: Vec2::splat(1.0),
            color: LINE_SHADOW,
        },
        Pickable::IGNORE,
    )
}

fn caption_panel() -> Node {
    Node {
        padding: UiRect::axes(px(16), px(6)),
        border_radius: BorderRadius::all(px(10)),
        ..default()
    }
}

fn notice_image(images: &mut Assets<Image>, bytes: &[u8]) -> Handle<Image> {
    let image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("embedded navigation artwork");
    images.add(image)
}

/// Nine-slicing preserves the soft corners and feathered edge depth at either line count.
fn cloud_backing(images: Option<&mut Assets<Image>>) -> impl Bundle {
    let sprite = images.map_or_else(ImageNode::default, |images| {
        ImageNode::new(notice_image(
            images,
            include_bytes!("../../../timefly/images/caption-cloud.png"),
        ))
    });
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(-12),
            right: px(-12),
            top: px(-12),
            bottom: px(-12),
            ..default()
        },
        ImageNode {
            color: LINE_BACKING,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(24.0),
                ..default()
            }),
            ..sprite
        },
        Pickable::IGNORE,
    )
}

/// The centred line's two phrases, side by side or, in a narrow view, one above the other.
fn spawn_line(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Node {
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                // Source Serif 4's space at 24 px, rounded to a layout pixel.
                column_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            for part in [ReconstructLineText::Lead, ReconstructLineText::Date] {
                line.spawn((
                    part,
                    Text::default(),
                    narrative_style(LINE_FONT_PX),
                    TextLayout::justify(Justify::Center),
                ));
            }
        });
}

fn spawn_notices(
    mut commands: Commands,
    mut images: Option<ResMut<Assets<Image>>>,
    mut glass_materials: Option<ResMut<Assets<TimeGlassMaterial>>>,
    mut faucet_materials: Option<ResMut<Assets<FaucetMaterial>>>,
) {
    commands
        .spawn((
            Name::new("Descending caption"),
            DescendingCaption,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(40),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        max_width: percent(100),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..caption_panel()
                    },
                    BackgroundColor(LINE_BACKING),
                    Pickable::IGNORE,
                ))
                .with_children(|panel| {
                    panel.spawn((
                        DescendingCaptionText,
                        Text::new(CAPTION_TEXT),
                        narrative_style(LINE_FONT_PX),
                        TextLayout::justify(Justify::Center),
                    ));
                    panel.spawn((
                        DescendingCaptionDetail,
                        Text::default(),
                        narrative_style(DOING_FONT_PX),
                        TextLayout::justify(Justify::Center),
                        Node {
                            display: Display::None,
                            ..default()
                        },
                    ));
                });
        });
    // The long-hold line: where the caption is, in its style (one line at a time).
    commands
        .spawn((
            Name::new("Reconstruct line"),
            ReconstructLine,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|overlay| {
            clock::spawn(overlay);
            overlay
                .spawn((
                    stage::DiveColumn,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        top: percent(40),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: px(8),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    column
                        .spawn((
                            Node {
                                max_width: percent(100),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..caption_panel()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|panel| {
                            panel.spawn(cloud_backing(images.as_deref_mut()));
                            spawn_line(panel);
                            panel.spawn((
                                DoingLine::default(),
                                Text::default(),
                                narrative_style(DOING_FONT_PX),
                                TextLayout::justify(Justify::Center),
                                Node {
                                    display: Display::None,
                                    ..default()
                                },
                            ));
                        });
                    column.spawn(stage::frame());
                });
        });
    stage::spawn(&mut commands, images.as_deref_mut()).with_children(|stage| {
        time_glass::spawn(stage, images.as_deref_mut(), glass_materials.as_deref_mut());
        faucet::spawn(stage, faucet_materials.as_deref_mut());
    });
    // Short and out of the way: near the top, smaller and fainter than the caption.
    commands
        .spawn((
            Name::new("Fallback notice"),
            FallbackNotice,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(8),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_child((
            Text::new(FALLBACK_NOTICE_TEXT),
            TextFont::from_font_size(16.0),
            TextColor(TEXT_COLOR.with_alpha(0.7)),
            Pickable::IGNORE,
        ));
    // Non-blocking WebGL status pill centered on screen while early region frames construct buildings.
    commands
        .spawn((
            Name::new("Building construction notice"),
            BuildingNotice::default(),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        max_width: percent(100),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(2),
                        ..caption_panel()
                    },
                    BackgroundColor(LINE_BACKING),
                    Pickable::IGNORE,
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new(BUILDING_TEXT),
                        narrative_style(DOING_FONT_PX),
                        TextLayout::justify(Justify::Center),
                    ));
                    panel.spawn((
                        BuildingNoticeDetail,
                        Text::default(),
                        narrative_style(BUILDING_DETAIL_FONT_PX),
                        TextLayout::justify(Justify::Center),
                        Node {
                            display: Display::None,
                            ..default()
                        },
                    ));
                });
        });
}

/// The overlay nodes' own queries: mutually exclusive so all can be borrowed together.
type CaptionNode = (
    With<DescendingCaption>,
    Without<DescendingCaptionDetail>,
    Without<FallbackNotice>,
    Without<ReconstructLine>,
    Without<BuildingNotice>,
);
type NoticeNode = (
    With<FallbackNotice>,
    Without<DescendingCaption>,
    Without<DescendingCaptionDetail>,
    Without<ReconstructLine>,
    Without<BuildingNotice>,
);
type ReconstructNode = (
    With<ReconstructLine>,
    Without<DescendingCaption>,
    Without<DescendingCaptionDetail>,
    Without<FallbackNotice>,
    Without<BuildingNotice>,
);
type CaptionDetailNode = (
    With<DescendingCaptionDetail>,
    Without<ReconstructLineText>,
    Without<DescendingCaptionText>,
    Without<DescendingCaption>,
    Without<FallbackNotice>,
    Without<ReconstructLine>,
    Without<BuildingNotice>,
);
type CaptionTextNode = (
    With<DescendingCaptionText>,
    Without<DescendingCaptionDetail>,
    Without<ReconstructLineText>,
);
type BuildingDetailNode = (With<BuildingNoticeDetail>, Without<BuildingNotice>);

/// The caption, line and notice nodes.
#[derive(SystemParam)]
struct NavUi<'w, 's> {
    caption: Query<'w, 's, &'static mut Node, CaptionNode>,
    notice: Query<'w, 's, &'static mut Node, NoticeNode>,
    reconstruct: Query<'w, 's, &'static mut Node, ReconstructNode>,
    reconstruct_text: Query<'w, 's, (&'static ReconstructLineText, &'static mut Text)>,
    caption_text: Query<'w, 's, &'static mut Text, CaptionTextNode>,
    caption_detail: Query<'w, 's, (&'static mut Node, &'static mut Text), CaptionDetailNode>,
}

/// Shows or hides a UI node.
fn show_node(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// The caption and optional second line: navigation's, or [`GROUND_TEXT`] with the current
/// [`GroundWarmUpStage`] while the ground's shader holds the browser. That is at once everywhere
/// but on WebGL.
fn caption_parts(
    notices: &NavigationNotices,
    ground_stage: Option<GroundWarmUpStage>,
) -> Option<(&'static str, Option<&'static str>)> {
    if notices.caption && notices.resume_held.is_none() {
        Some((notices.resuming.unwrap_or(CAPTION_TEXT), None))
    } else if let Some(stage) = ground_stage
        && notices.age.is_none()
        && notices.resume_held.is_none()
    {
        Some((GROUND_TEXT, Some(ground_detail_text(stage))))
    } else {
        None
    }
}

fn present_notices(
    notices: Res<NavigationNotices>,
    ground: Option<Res<GroundWarmUp>>,
    mut ui: NavUi,
) {
    // A resumed flight whose region is late: its caption moves to the centred line, over the
    // hourglass.
    let line = if notices.resume_held.is_some() {
        Some((
            notices.resuming.unwrap_or(RESUME_CAPTION_TEXT),
            String::new(),
        ))
    } else {
        notices.age.map(|age| line_phrases(age, notices.motion))
    };
    if let Some((lead, date)) = line {
        for (part, mut text) in &mut ui.reconstruct_text {
            let phrase = match part {
                ReconstructLineText::Lead => lead,
                ReconstructLineText::Date => &date,
            };
            if text.0 != phrase {
                text.0 = phrase.to_owned();
            }
        }
    }
    for mut node in &mut ui.reconstruct {
        show_node(
            &mut node,
            notices.age.is_some() || notices.resume_held.is_some(),
        );
    }
    let ground_stage = if cfg!(feature = "webgl") {
        ground.as_deref().map(GroundWarmUp::stage)
    } else {
        None
    };
    let parts = caption_parts(&notices, ground_stage);
    let detail = parts.and_then(|(_, detail)| detail);
    if let Some((lead, _)) = parts {
        for mut text in &mut ui.caption_text {
            if text.0 != lead {
                text.0 = lead.to_owned();
            }
        }
    }
    for (mut node, mut text) in &mut ui.caption_detail {
        show_node(&mut node, detail.is_some());
        if let Some(line) = detail
            && text.0 != line
        {
            text.0 = line.to_owned();
        }
    }
    for mut node in &mut ui.caption {
        show_node(&mut node, parts.is_some());
    }
    for mut node in &mut ui.notice {
        show_node(&mut node, notices.notice);
    }
}

fn present_doing(
    notices: Res<NavigationNotices>,
    time: Res<Time<Real>>,
    mut lines: Query<(&mut DoingLine, &mut Text, &mut Node)>,
) {
    for (mut line, mut text, mut node) in &mut lines {
        let doing = line.advance(notices.doing, time.delta_secs());
        show_node(&mut node, doing.is_some());
        let words = doing.map(doing_text).unwrap_or_default();
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn present_building_notice(
    notices: Res<NavigationNotices>,
    ground: Option<Res<GroundWarmUp>>,
    construction: Option<Res<BuildingConstruction>>,
    time: Res<Time<Real>>,
    mut pill: Query<(&mut BuildingNotice, &mut Node), Without<BuildingNoticeDetail>>,
    mut detail: Query<(&mut Node, &mut Text), BuildingDetailNode>,
) {
    let construction = construction.as_deref().copied().unwrap_or_default();
    let active = cfg!(feature = "webgl") && construction.active;
    let blocked = notices.age.is_some()
        || notices.resume_held.is_some()
        || notices.caption
        || notices.notice
        || (cfg!(feature = "webgl") && ground.is_some());
    let dt = time.delta_secs();
    let mut shown_stage = None;
    for (mut notice, mut node) in &mut pill {
        let (shown, stage) = notice.advance(active, construction.stage, blocked, dt);
        show_node(&mut node, shown);
        shown_stage = stage;
    }
    let detail_line = shown_stage.map(building_detail_text);
    for (mut node, mut text) in &mut detail {
        show_node(&mut node, detail_line.is_some());
        if let Some(line) = &detail_line
            && text.0 != *line
        {
            text.0.clone_from(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grounds_line_gives_way_to_navigations() {
        let parts = |notices: NavigationNotices, stage| caption_parts(&notices, Some(stage));
        for stage in [
            GroundWarmUpStage::Starting,
            GroundWarmUpStage::BuildingPipeline,
            GroundWarmUpStage::UploadingTextures,
            GroundWarmUpStage::CompilingShader,
        ] {
            assert_eq!(
                parts(NavigationNotices::default(), stage),
                Some((GROUND_TEXT, Some(ground_detail_text(stage))))
            );
        }
        assert_eq!(caption_parts(&NavigationNotices::default(), None), None);
        let descending = NavigationNotices {
            caption: true,
            ..default()
        };
        assert_eq!(
            parts(descending, GroundWarmUpStage::CompilingShader),
            Some((CAPTION_TEXT, None))
        );
        let held = NavigationNotices {
            caption: true,
            resume_held: Some(timefly_core::deep_time::YearsBp(0.0)),
            ..default()
        };
        assert_eq!(parts(held, GroundWarmUpStage::CompilingShader), None);
        let reconstructing = NavigationNotices {
            age: Some(timefly_core::deep_time::YearsBp(21_000.0)),
            ..default()
        };
        assert_eq!(
            parts(reconstructing, GroundWarmUpStage::CompilingShader),
            None
        );
    }

    #[test]
    fn a_step_stays_up_long_enough_to_read_and_its_percentage_moves_freely() {
        use timefly_core::work::Step;

        let mut line = DoingLine::default();
        let ground = |done| Some(Doing::counted(Step::Ground, done, 100));
        let step = |step: Step| Some(Doing::from(step));
        // The first step shows at once, and holds against a quick successor.
        assert_eq!(line.advance(step(Step::Maps), 0.1), step(Step::Maps));
        assert_eq!(line.advance(step(Step::Climate), 0.1), step(Step::Maps));
        // Steps that came and went meanwhile are skipped.
        assert_eq!(line.advance(ground(1), STEP_HOLD_S), ground(1));
        assert_eq!(line.advance(ground(2), 0.01), ground(2));
        assert_eq!(line.advance(step(Step::Finish), 0.01), ground(2));
        // The hold's end takes it away at once, and the next hold starts afresh.
        assert_eq!(line.advance(None, 0.01), None);
        assert_eq!(line.advance(step(Step::Maps), 0.01), step(Step::Maps));
    }

    #[test]
    fn the_date_wraps_as_a_phrase_and_rejoins_when_the_view_widens() {
        use bevy::camera::RenderTargetInfo;
        use bevy::text::ComputedTextBlock;
        use timefly_core::deep_time::YearsBp;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
            bevy::text::TextPlugin,
            bevy::input::InputPlugin,
            WindowPlugin::default(),
            bevy::ui::UiPlugin,
            bevy::picking::DefaultPickingPlugins,
            crate::scene::fonts::UiFontsPlugin,
            NavNoticeUiPlugin,
        ))
        .init_asset::<bevy::image::TextureAtlasLayout>()
        .insert_resource(NavigationNotices {
            age: Some(YearsBp(21_000.)),
            doing: Some(Doing::counted(timefly_core::work::Step::Ground, 40, 100)),
            ..default()
        });
        let camera = app.world_mut().spawn((Camera2d, IsDefaultUiCamera)).id();
        for (width, wrapped) in [(960, false), (640, true), (960, false)] {
            app.world_mut()
                .get_mut::<Camera>(camera)
                .unwrap()
                .computed
                .target_info = Some(RenderTargetInfo {
                physical_size: UVec2::new(width, 540),
                scale_factor: 1.0,
            });
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            let mut lead_y = None;
            let mut date_y = None;
            for (part, text, transform, block) in world
                .query::<(
                    &ReconstructLineText,
                    &Text,
                    &UiGlobalTransform,
                    &ComputedTextBlock,
                )>()
                .iter(world)
            {
                assert_eq!(block.buffer().len(), 1, "{width}: {}", text.0);
                match part {
                    ReconstructLineText::Lead => {
                        assert!(text.0.ends_with("was"));
                        lead_y = Some(transform.translation.y);
                    }
                    ReconstructLineText::Date => date_y = Some(transform.translation.y),
                }
            }
            let (lead, date) = (lead_y.unwrap(), date_y.unwrap());
            if wrapped {
                assert!(lead < date);
            } else {
                assert_eq!(lead, date);
            }
            // What the region is at reads under both, on one row.
            let (doing, at, block) = world
                .query_filtered::<(&Text, &UiGlobalTransform, &ComputedTextBlock), With<DoingLine>>(
                )
                .single(world)
                .unwrap();
            assert_eq!(doing.0, "Shaping the ground… 40%");
            assert_eq!(block.buffer().len(), 1);
            assert!(at.translation.y > date);
        }
    }

    /// WCAG relative luminance of a linear-RGB colour.
    fn luminance(c: LinearRgba) -> f32 {
        0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue
    }

    /// WCAG contrast ratio between two luminances.
    fn contrast(a: f32, b: f32) -> f32 {
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The backing laid over a ground colour, blended in linear light as the GPU does.
    fn backed(ground: LinearRgba) -> LinearRgba {
        let back = LinearRgba::from(LINE_BACKING);
        let a = back.alpha;
        LinearRgba::rgb(
            back.red * a + ground.red * (1.0 - a),
            back.green * a + ground.green * (1.0 - a),
            back.blue * a + ground.blue * (1.0 - a),
        )
    }

    #[test]
    fn the_centred_lines_read_over_white_cloud_and_black_ground() {
        let text = luminance(LinearRgba::from(LINE_TEXT));
        assert_eq!(
            LinearRgba::from(LINE_TEXT).alpha,
            1.0,
            "the text is not faded"
        );
        // WCAG AA's 4.5:1 for body text (stricter than the 3:1 for 24 px), over the worst
        // cases at either end. The GPU blends in linear light, so over white cloud the backing
        // comes out much lighter than its alpha suggests: 0.78 read as mid-grey.
        for (ground, name) in [
            (LinearRgba::WHITE, "white cloud"),
            (LinearRgba::BLACK, "black ground"),
        ] {
            let ratio = contrast(text, luminance(backed(ground)));
            assert!(ratio >= 4.5, "{ratio:.2}:1 over {name}");
        }
    }

    #[test]
    fn the_building_construction_notice_holds_briefly_and_yields_to_overlays() {
        let mut notice = BuildingNotice::default();
        let placing_1 = Some(BuildingConstructionStage::PlacingTiles { done: 1, total: 20 });
        let placing_2 = Some(BuildingConstructionStage::PlacingTiles { done: 2, total: 20 });
        let spawning = Some(BuildingConstructionStage::SpawningBuildings {
            done: 64,
            total: 200,
        });
        assert_eq!(notice.advance(false, None, false, 0.1), (false, None));
        assert_eq!(
            notice.advance(true, placing_1, false, 0.1),
            (true, placing_1)
        );
        // Counts within the same phase update immediately without waiting for STEP_HOLD_S.
        assert_eq!(
            notice.advance(true, placing_2, false, 0.05),
            (true, placing_2)
        );
        // A different phase waits for STEP_HOLD_S so brief bursts do not flicker.
        assert_eq!(
            notice.advance(true, spawning, false, 0.05),
            (true, placing_2)
        );
        // Holds briefly after a short burst finishes, keeping the last detail line steady.
        assert_eq!(notice.advance(false, None, false, 0.2), (true, placing_2));
        assert_eq!(
            notice.advance(false, None, false, BUILDING_HOLD_S),
            (false, None)
        );
        // After STEP_HOLD_S elapses, switching to a new phase takes effect immediately.
        assert_eq!(
            notice.advance(true, placing_1, false, 0.05),
            (true, placing_1)
        );
        assert_eq!(
            notice.advance(true, spawning, false, STEP_HOLD_S),
            (true, spawning)
        );
        // Yields immediately to higher-priority overlays.
        assert_eq!(notice.advance(true, spawning, true, 0.05), (false, None));
    }

    #[test]
    fn building_detail_text_formats_every_stage() {
        assert_eq!(
            building_detail_text(BuildingConstructionStage::LoadingModels),
            "Loading building models…"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::LoadingSurveys { done: 2, total: 5 }),
            "Downloading building surveys… 2/5"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::PlacingTiles { done: 4, total: 25 }),
            "Laying out areas… 4/25"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::PlacingTiles { done: 0, total: 0 }),
            "Laying out areas…"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::InstallingTiles { done: 7, total: 25 }),
            "Preparing districts… 7/25"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::SpawningBuildings {
                done: 64,
                total: 200,
            }),
            "Placing nearby buildings… 64/200"
        );
        assert_eq!(
            building_detail_text(BuildingConstructionStage::PopulatingSkyline {
                done: 2048,
                total: 3500,
            }),
            "Building the skyline… 2048/3500"
        );
    }

    #[test]
    fn the_building_construction_notice_spawns_centered() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_systems(Startup, spawn_notices);
        app.update();
        let world = app.world_mut();
        let (node, pickable) = world
            .query_filtered::<(&Node, &Pickable), With<BuildingNotice>>()
            .single(world)
            .expect("building construction notice");
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_eq!(node.left, px(0));
        assert_eq!(node.right, px(0));
        assert_eq!(node.top, px(0));
        assert_eq!(node.bottom, px(0));
        assert_eq!(node.justify_content, JustifyContent::Center);
        assert_eq!(node.align_items, AlignItems::Center);
        assert_eq!(node.display, Display::None);
        assert_eq!(*pickable, Pickable::IGNORE);
        let (detail_node, detail_text) = world
            .query_filtered::<(&Node, &Text), With<BuildingNoticeDetail>>()
            .single(world)
            .expect("building construction detail line");
        assert_eq!(detail_node.display, Display::None);
        assert!(detail_text.0.is_empty());
    }
}
