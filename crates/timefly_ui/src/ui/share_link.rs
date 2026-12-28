//! Shared views: the link button in the top-right corner copies a link to exactly what is on
//! screen (`session::snapshot::link`). Whoever opens the link starts there: the same place,
//! height, heading, camera and date.
//!
//! - **On the web** the button takes a bug shot (`super::bug_shot`), as `F12` does: it downloads
//!   the picture too, and the link stands in for the desktop's sidecar. The link is this page's
//!   own address with the view as its `view` parameter. Of the parameters the page was opened
//!   with, only those that change what the world looks like ([`SCENE_FLAGS`]) go along; the
//!   player's own settings do not.
//! - **On the desktop** the button, left of the bug shot's, copies the link and nothing else
//!   ([`LinkRequested`]). The link opens the web game ([`WEB_GAME`]), with the same flags.
//! - **The clipboard** can refuse (an insecure page, a browser that wants the click itself). The
//!   link then goes into the address bar, where it can be copied by hand, and the toast says so.
//!   The desktop has no address bar: its log has the link.
//! - **Opening one** (`--view`, `?view=`) goes through the saved flight's restore
//!   ([`RestoreKind::Link`]). The camera is held until the first input. From then on the flight
//!   is the player's own, so the view leaves the address: a reload resumes the flight, while a
//!   reload before any input shows the shared view again.
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use timefly_flow::RestoreStage;

use super::bug_shot::{LastShot, ShotRequested, ShotToast, corner_button, take_shot};
use super::copyable::{ClipboardWriter, CopyableUiPlugin, Write};
use super::{PANEL_COLOR, TEXT_COLOR};
use crate::application::position::update_fly_place;
use crate::diagnostics::session::UtcTime;
use crate::night::NightPreview;
use crate::scene::GlobeRenderStatus;
use crate::session::snapshot::link::{LinkError, VIEW_PARAM, WEB_GAME, encode};
use crate::session::snapshot::{HeldCamera, RestoreKind, ShotRestore, ShotSources};
use crate::terrain::TerrainOptions;

/// The launch parameters a link hands on: they change what the world looks like.
const SCENE_FLAGS: [&str; 2] = [NIGHT, NO_DUNES];
const NIGHT: &str = "night";
const NO_DUNES: &str = "no-dunes";

/// The toast once the link is on the clipboard.
pub const COPIED_TEXT: &str = "Link to this view copied";
/// The toast when the browser refused the clipboard.
pub const REFUSED_TEXT: &str =
    "The browser refused the clipboard: copy the link from the address bar instead";
/// The desktop's toast when the system refused the clipboard.
pub const NOT_COPIED_TEXT: &str = "The link could not be copied to the clipboard";
/// The desktop's toast when there is no view to link to.
pub const NOTHING_TO_SHARE_TEXT: &str = "Nothing to share yet";
/// The toast when this build makes the shared place from other data than the sender's did.
pub const UPDATED_TEXT: &str =
    "The game has been updated since this link was made, so details may differ";
/// The toast when the shared camera would now be underground.
pub const CHANGED_TEXT: &str =
    "The ground has changed here since this link was made, so the view is not quite the same";
/// The toast when the shared place would not load.
pub const FAILED_TEXT: &str = "The shared place could not be loaded";

/// The toast for a link that cannot be read.
pub fn unreadable_text(error: &LinkError) -> String {
    format!("Could not open the shared view: {error}")
}

/// The page's address, which links are made from: `base` up to the query, and the query with
/// its `?` (or empty).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageAddress {
    pub base: String,
    pub query: String,
}

impl PageAddress {
    /// The web game's page, opened with the scene's `flags`.
    fn web_game(flags: &[&str]) -> PageAddress {
        PageAddress {
            base: WEB_GAME.to_string(),
            query: String::new(),
        }
        .with_query(flags.iter().copied())
    }

    fn parameters(&self) -> impl Iterator<Item = &str> {
        self.query
            .trim_start_matches('?')
            .split('&')
            .filter(|pair| !pair.is_empty())
    }

    fn with_query<'a>(&self, parameters: impl Iterator<Item = &'a str>) -> PageAddress {
        let joined = parameters.collect::<Vec<_>>().join("&");
        PageAddress {
            base: self.base.clone(),
            query: if joined.is_empty() {
                joined
            } else {
                format!("?{joined}")
            },
        }
    }

    /// The address that opens the view `code` ([`encode`]).
    fn linking_to(&self, code: &str) -> PageAddress {
        let view = format!("{VIEW_PARAM}={code}");
        let kept = self.parameters().filter(|pair| SCENE_FLAGS.contains(pair));
        self.with_query(kept.chain([view.as_str()]))
    }

    /// The address without its shared view.
    fn without_view(&self) -> PageAddress {
        self.without(VIEW_PARAM)
    }

    /// The address without the parameter `name`.
    fn without(&self, name: &str) -> PageAddress {
        self.with_query(
            self.parameters()
                .filter(|pair| pair.split('=').next() != Some(name)),
        )
    }

    fn text(&self) -> String {
        format!("{}{}", self.base, self.query)
    }
}

/// The page the game runs in; `None` natively, where there is no address bar.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct SharePage(pub Option<PageAddress>);

impl SharePage {
    /// The page this game runs in.
    fn here() -> SharePage {
        #[cfg(target_arch = "wasm32")]
        {
            SharePage(web::address())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            SharePage(None)
        }
    }

    /// Takes the launch parameter `name` out of the address, so a reload does not bring it back.
    pub(crate) fn forget(&mut self, name: &str) {
        if let Some(address) = &self.0
            && address
                .parameters()
                .any(|pair| pair.split('=').next() == Some(name))
        {
            self.show(address.without(name));
        }
    }

    /// Shows `address` in the address bar, without loading it or adding to the history.
    fn show(&mut self, address: PageAddress) {
        #[cfg(target_arch = "wasm32")]
        web::replace_address(&address.text());
        self.0 = Some(address);
    }
}

/// Why the link the game was opened with could not be read, until a toast has said so.
#[derive(Resource, Clone, Debug)]
pub struct UnreadableLink(pub LinkError);

/// Asks for a link to what is on screen, without a picture (the desktop's button).
#[derive(Message, Copy, Clone, Debug, Default, PartialEq, Eq)]
struct LinkRequested;

/// The flags the desktop was launched with that change what the world looks like.
#[derive(SystemParam)]
struct SceneFlags<'w> {
    night: Option<Res<'w, NightPreview>>,
    terrain: Option<Res<'w, TerrainOptions>>,
}

impl SceneFlags<'_> {
    /// Those set, of [`SCENE_FLAGS`].
    fn set(&self) -> Vec<&'static str> {
        let no_dunes = self.terrain.as_ref().is_some_and(|t| !t.dunes);
        [(self.night.is_some(), NIGHT), (no_dunes, NO_DUNES)]
            .into_iter()
            .filter_map(|(set, flag)| set.then_some(flag))
            .collect()
    }
}

/// The link being copied, until the clipboard answers.
#[derive(Resource, Default)]
struct Sharing(Option<(PageAddress, Write)>);

#[derive(Component)]
struct ShareButton;

/// The link button, and what is said of the link the game was opened with.
pub(super) struct ShareLinkPlugin {
    /// Whether the button only copies a link, to the web game, and stands beside the bug shot's
    /// (the desktop). On the web it is the bug shot's button.
    pub(super) desktop: bool,
}

impl Plugin for ShareLinkPlugin {
    #[tracing::instrument(name = "ShareLinkPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<CopyableUiPlugin>() {
            app.add_plugins(CopyableUiPlugin);
        }
        app.world_mut().get_resource_or_insert_with(SharePage::here);
        app.init_resource::<Sharing>()
            .add_systems(Update, (share_shot.after(take_shot), answer_share).chain())
            .add_systems(
                Update,
                report_unreadable.run_if(resource_exists::<UnreadableLink>),
            )
            // After `Update`'s commands: the restore holds the camera through one.
            .add_systems(Last, follow_opening.run_if(resource_exists::<ShotRestore>));
        if self.desktop {
            app.add_message::<LinkRequested>()
                .add_systems(Startup, |mut commands: Commands| {
                    spawn_button(&mut commands, 1).observe(request::<LinkRequested>);
                })
                .add_systems(
                    Update,
                    share_view
                        .run_if(on_message::<LinkRequested>)
                        .after(update_fly_place)
                        .before(answer_share),
                );
        } else {
            app.add_systems(Startup, |mut commands: Commands| {
                spawn_button(&mut commands, 0).observe(request::<ShotRequested>);
            });
        }
    }
}

/// A click on the button asks for `M`.
fn request<M: Message + Default>(_: On<PointerClick>, mut requests: MessageWriter<M>) {
    requests.write(M::default());
}

/// Two links of a chain, drawn from boxes (the UI font has no such glyph), with `right_of_it`
/// other buttons between it and the corner.
fn spawn_button<'a>(commands: &'a mut Commands, right_of_it: u8) -> EntityCommands<'a> {
    let link = |left: f32, top: f32| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(11),
                height: px(6.5),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(-45.0)),
            BorderColor::all(TEXT_COLOR.with_alpha(0.85)),
            Pickable::IGNORE,
        )
    };
    commands.spawn((
        Name::new("Share link button"),
        ShareButton,
        corner_button(right_of_it),
        BackgroundColor(PANEL_COLOR),
        children![link(4.7, 8.6), link(10.3, 4.9)],
    ))
}

/// Hands `address` to the clipboard; [`answer_share`] says how that went.
fn copy_link(address: PageAddress, clipboard: &mut ClipboardWriter, sharing: &mut Sharing) {
    // The link itself, so a report's log leads back to the view.
    info!(link = address.text(), "a link to this view was made");
    let write = clipboard.write(address.text());
    sharing.0 = Some((address, write));
}

/// The desktop's button: a link to what is on screen, in the web game.
fn share_view(
    sources: ShotSources,
    flags: SceneFlags,
    mut clipboard: ClipboardWriter,
    mut sharing: ResMut<Sharing>,
    mut toast: ResMut<ShotToast>,
    time: Res<Time<Real>>,
) {
    let utc = UtcTime::from_unix_millis(crate::diagnostics::now_unix_millis());
    let Some(pose) = sources.pose(utc) else {
        toast.show(NOTHING_TO_SHARE_TEXT.to_string(), time.elapsed_secs_f64());
        return;
    };
    toast.clear();
    let address = PageAddress::web_game(&flags.set()).linking_to(&encode(&pose));
    copy_link(address, &mut clipboard, &mut sharing);
}

/// Packs a new shot's view into a link and hands it to the clipboard. The picture and the link
/// share one pose, so they show the same moment.
fn share_shot(
    last: Res<LastShot>,
    page: Res<SharePage>,
    mut shared: Local<Option<String>>,
    mut clipboard: ClipboardWriter,
    mut sharing: ResMut<Sharing>,
) {
    let (Some(page), Some(pose)) = (&page.0, &last.pose) else {
        return;
    };
    if shared.as_ref() == Some(&pose.file) {
        return;
    }
    *shared = Some(pose.file.clone());
    copy_link(page.linking_to(&encode(pose)), &mut clipboard, &mut sharing);
}

/// Says how the copy went; a refused link goes into the address bar, where there is one.
fn answer_share(
    mut sharing: ResMut<Sharing>,
    mut page: ResMut<SharePage>,
    mut toast: ResMut<ShotToast>,
    time: Res<Time<Real>>,
) {
    let Some(result) = sharing.0.as_ref().and_then(|(_, write)| write.answer()) else {
        return;
    };
    let Some((address, _)) = sharing.0.take() else {
        return;
    };
    let text = match result {
        Ok(()) => COPIED_TEXT,
        Err(error) => {
            warn!("could not copy the link to the clipboard: {error}");
            if page.0.is_some() {
                page.show(address);
                REFUSED_TEXT
            } else {
                NOT_COPIED_TEXT
            }
        }
    };
    toast.show_link(text, time.elapsed_secs_f64());
}

/// Says that the link the game was opened with was no good, once there is a globe to say it over.
fn report_unreadable(
    link: Res<UnreadableLink>,
    status: Option<Res<GlobeRenderStatus>>,
    time: Res<Time<Real>>,
    mut page: ResMut<SharePage>,
    mut toast: ResMut<ShotToast>,
    mut commands: Commands,
) {
    if !matches!(
        status.as_deref(),
        Some(GlobeRenderStatus::Interactive { .. })
    ) {
        return;
    }
    toast.show(unreadable_text(&link.0), time.elapsed_secs_f64());
    commands.remove_resource::<UnreadableLink>();
    if let Some(address) = page.0.as_ref().map(PageAddress::without_view) {
        page.show(address);
    }
}

/// How far an opened view has been followed.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
enum Opening {
    /// Not there yet.
    #[default]
    Underway,
    /// There, with the shared camera held.
    Held,
    /// The player's own flight now, or never there.
    Over,
}

/// The next step of an opened view, and what to tell the player about it.
fn opening_step(
    now: Opening,
    stage: RestoreStage,
    held: bool,
    updated: bool,
) -> (Opening, Option<&'static str>) {
    match (now, stage) {
        (Opening::Underway, RestoreStage::GaveUp) => (Opening::Over, Some(FAILED_TEXT)),
        (Opening::Underway, RestoreStage::Placed) if held => {
            (Opening::Held, updated.then_some(UPDATED_TEXT))
        }
        // The restore lets the camera go only where new ground is over it.
        (Opening::Underway, RestoreStage::Placed) => (Opening::Over, Some(CHANGED_TEXT)),
        (Opening::Underway, RestoreStage::Cancelled) => (Opening::Over, None),
        (Opening::Held, _) if !held => (Opening::Over, None),
        _ => (now, None),
    }
}

/// Tells the player if the opened view is not quite the shared one, and takes the view out of
/// the address once the flight is their own. A place that would not load stays in the address:
/// a reload tries it again.
fn follow_opening(
    restore: Res<ShotRestore>,
    held: Option<Res<HeldCamera>>,
    time: Res<Time<Real>>,
    mut opening: Local<Opening>,
    mut page: ResMut<SharePage>,
    mut toast: ResMut<ShotToast>,
) {
    if restore.kind != RestoreKind::Link || *opening == Opening::Over {
        return;
    }
    let (next, text) = opening_step(
        *opening,
        restore.stage,
        held.is_some(),
        restore.ground_changed(),
    );
    *opening = next;
    if let Some(text) = text {
        toast.show(text.to_string(), time.elapsed_secs_f64());
    }
    if next == Opening::Over
        && (restore.placed() || restore.cancelled())
        && let Some(address) = page.0.as_ref().map(PageAddress::without_view)
    {
        page.show(address);
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::PageAddress;

    pub(super) fn address() -> Option<PageAddress> {
        let location = web_sys::window()?.location();
        Some(PageAddress {
            base: format!("{}{}", location.origin().ok()?, location.pathname().ok()?),
            query: location.search().unwrap_or_default(),
        })
    }

    /// The address only names the view, so a browser that will not change it costs nothing.
    pub(super) fn replace_address(url: &str) {
        let replaced = web_sys::window()
            .ok_or(wasm_bindgen::JsValue::NULL)
            .and_then(|w| w.history())
            .and_then(|h| h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(url)));
        if let Err(error) = replaced {
            bevy::log::warn!("the address bar was not updated: {error:?}");
        }
    }
}

#[cfg(test)]
#[path = "tests/share_link.rs"]
mod tests;
