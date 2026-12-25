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
    ReconstructionMotion, line_phrases,
};
use crate::scene::fonts::FontRole;
use crate::terrain::ground_tiles::GroundWarmUp;

mod clock;
mod faucet;
mod hourglass;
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
                    clock::animate,
                    faucet::animate,
                    hourglass::animate,
                    time_glass::animate,
                )
                    .after(NavigationSystems),
            );
        app.add_plugins(faucet::FaucetMaterialPlugin);
        if !app.is_plugin_added::<TimeGlassMaterialPlugin>() {
            app.add_plugins(TimeGlassMaterialPlugin);
        }
        if app.get_sub_app(bevy::render::RenderApp).is_some() {
            app.add_systems(Update, time_glass::bind_eras.after(time_glass::animate));
        }
    }
}

/// The caption while the ground's shader holds the browser ([`GroundWarmUp`]).
const GROUND_TEXT: &str = "Preparing the ground\u{2026}";

/// The "Descending..." caption.
#[derive(Component)]
pub struct DescendingCaption;

/// The caption's text: [`CAPTION_TEXT`], or [`RESUME_CAPTION_TEXT`] while a resumed flight
/// descends to its saved place.
#[derive(Component)]
pub struct DescendingCaptionText;

/// The centred "Reconstructing the world as it was …" line's node, and its text.
#[derive(Component)]
pub struct ReconstructLine;

#[derive(Component)]
pub enum ReconstructLineText {
    Lead,
    Date,
}

/// The "terrain detail unavailable here" notice.
#[derive(Component)]
pub struct FallbackNotice;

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
fn narrative_style() -> impl Bundle {
    (
        FontRole::Narrative.text_font(24.0),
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
            include_bytes!("../../images/caption-cloud.png"),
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
        .with_child((
            DescendingCaptionText,
            Text::new(CAPTION_TEXT),
            narrative_style(),
            caption_panel(),
            BackgroundColor(LINE_BACKING),
        ));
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
                    hourglass::DiveColumn,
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
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::Center,
                                // Source Serif 4's space at 24 px, rounded to a layout pixel.
                                column_gap: px(6),
                                ..caption_panel()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|line| {
                            line.spawn(cloud_backing(images.as_deref_mut()));
                            for part in [ReconstructLineText::Lead, ReconstructLineText::Date] {
                                line.spawn((
                                    part,
                                    Text::default(),
                                    narrative_style(),
                                    TextLayout::justify(Justify::Center),
                                ));
                            }
                        });
                    column.spawn(hourglass::node(images.as_deref_mut()));
                    time_glass::spawn(
                        column,
                        images.as_deref_mut(),
                        glass_materials.as_deref_mut(),
                    );
                    faucet::spawn(column, faucet_materials.as_deref_mut());
                });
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
}

/// The three overlay nodes' own queries: each excludes the other two, so all can be borrowed.
type CaptionNode = (
    With<DescendingCaption>,
    Without<FallbackNotice>,
    Without<ReconstructLine>,
);
type NoticeNode = (
    With<FallbackNotice>,
    Without<DescendingCaption>,
    Without<ReconstructLine>,
);
type ReconstructNode = (
    With<ReconstructLine>,
    Without<DescendingCaption>,
    Without<FallbackNotice>,
);

/// The caption, line and notice nodes.
#[derive(SystemParam)]
struct NavUi<'w, 's> {
    caption: Query<'w, 's, &'static mut Node, CaptionNode>,
    notice: Query<'w, 's, &'static mut Node, NoticeNode>,
    reconstruct: Query<'w, 's, &'static mut Node, ReconstructNode>,
    reconstruct_text: Query<'w, 's, (&'static ReconstructLineText, &'static mut Text)>,
    caption_text: Query<
        'w,
        's,
        &'static mut Text,
        (With<DescendingCaptionText>, Without<ReconstructLineText>),
    >,
}

/// Shows or hides a UI node.
fn show_node(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// The caption: navigation's, or [`GROUND_TEXT`] while the ground's shader holds the browser. That
/// is at once everywhere but on WebGL.
fn caption(notices: &NavigationNotices, prepares_ground: bool) -> Option<&'static str> {
    if notices.caption && !notices.resume_held {
        Some(notices.resuming.unwrap_or(CAPTION_TEXT))
    } else if prepares_ground && notices.age.is_none() && !notices.resume_held {
        Some(GROUND_TEXT)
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
    let line = if notices.resume_held {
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
        show_node(&mut node, notices.age.is_some() || notices.resume_held);
    }
    let caption = caption(&notices, cfg!(feature = "webgl") && ground.is_some());
    if let Some(caption) = caption {
        for mut text in &mut ui.caption_text {
            if text.0 != caption {
                text.0 = caption.to_owned();
            }
        }
    }
    for mut node in &mut ui.caption {
        show_node(&mut node, caption.is_some());
    }
    for mut node in &mut ui.notice {
        show_node(&mut node, notices.notice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grounds_line_gives_way_to_navigations() {
        let caption = |notices: NavigationNotices| caption(&notices, true);
        assert_eq!(caption(NavigationNotices::default()), Some(GROUND_TEXT));
        assert_eq!(super::caption(&NavigationNotices::default(), false), None);
        let descending = NavigationNotices {
            caption: true,
            ..default()
        };
        assert_eq!(caption(descending), Some(CAPTION_TEXT));
        let held = NavigationNotices {
            caption: true,
            resume_held: true,
            ..default()
        };
        assert_eq!(caption(held), None);
        let reconstructing = NavigationNotices {
            age: Some(timefly_core::deep_time::YearsBp(21_000.0)),
            ..default()
        };
        assert_eq!(caption(reconstructing), None);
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
}
