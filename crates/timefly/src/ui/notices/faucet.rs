//! The late water's faucet: while a region is redrawn at its own date because its rivers and
//! lakes came late, a brass tap pours into a valley whose lake rises. The redraw has no known
//! length, so once the lake is full it overflows for as long as the wait lasts, and never starts
//! again from empty; the overflow falls on to the foot of the view, so the faucet's picture
//! reaches down there (owner's asks, 2026-12-24). It is painted live (`faucet.wesl`) from
//! `crate::cloud::waterworks`, which also flies the fly round it.

use bevy::asset::uuid_handle;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::stage::picture_node;
use super::{NavigationNotices, ReconstructionMotion, show_node};
use crate::cloud::waterworks::Works;

const SHADER: Handle<Shader> = uuid_handle!("b7f0a4d2-5c1e-4e83-8a96-2d9c60e7f314");

/// The faucet fades in over this (s).
const FADE_IN_S: f64 = 0.3;

/// What the shader draws. `pour`: (how full the lake is, seconds the water has run, opacity,
/// seconds the overflow has run). `turn`: (the cosine and sine of the block's turn, seconds
/// since the last splash, how far along the block from the stream it was).
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct FaucetParams {
    pub pour: Vec4,
    pub turn: Vec4,
}

impl FaucetParams {
    /// The faucet `elapsed_s` after it opened.
    pub fn at(elapsed_s: f64) -> Self {
        let works = Works::at(elapsed_s as f32);
        let (sin, cos) = works.turn.sin_cos();
        Self {
            pour: Vec4::new(
                works.fill,
                elapsed_s as f32,
                (elapsed_s / FADE_IN_S).clamp(0.0, 1.0) as f32,
                works.spilled_s,
            ),
            turn: Vec4::new(cos, sin, works.splashed_s, works.splash_x()),
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FaucetMaterial {
    #[uniform(0)]
    pub params: FaucetParams,
}

impl UiMaterial for FaucetMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The faucet node, with what it shows this frame.
#[derive(Component, Default, Debug)]
pub(super) struct Faucet {
    params: FaucetParams,
}

impl Faucet {
    /// How long ago its tap opened (s).
    pub(super) fn elapsed_s(&self) -> f32 {
        self.params.pour.y
    }
}

/// The faucet's shader and material, where there is a renderer.
pub(super) struct FaucetMaterialPlugin;

impl Plugin for FaucetMaterialPlugin {
    #[tracing::instrument(name = "FaucetMaterialPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if app.get_sub_app(RenderApp).is_none() {
            return;
        }
        let shader = Shader::from_wesl(
            include_str!("../../../assets/shaders/faucet.wesl"),
            "embedded://timefly/faucet.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(SHADER.id(), shader);
        app.add_plugins(UiMaterialPlugin::<FaucetMaterial>::default())
            .add_systems(Update, pour.after(animate));
    }
}

/// The faucet's node: hidden until late water shows it. It draws only where the material's
/// assets exist (headless tests have none).
pub(super) fn spawn(
    column: &mut ChildSpawnerCommands,
    materials: Option<&mut Assets<FaucetMaterial>>,
) {
    let mut faucet = column.spawn((
        Name::new("Late water faucet"),
        Faucet::default(),
        picture_node(),
        Pickable::IGNORE,
    ));
    if let Some(materials) = materials {
        faucet.insert(MaterialNode(materials.add(FaucetMaterial {
            params: FaucetParams::default(),
        })));
    }
}

/// Whether the faucet shows: over the long hold's line for late water.
pub(super) fn shown(notices: &NavigationNotices) -> bool {
    notices.age.is_some() && notices.motion == ReconstructionMotion::LateWater
}

pub(super) fn animate(
    notices: Res<NavigationNotices>,
    time: Res<Time<Real>>,
    mut opened: Local<Option<f64>>,
    mut faucet: Single<(&mut Node, &mut Faucet)>,
) {
    let (node, faucet) = &mut *faucet;
    let shown = shown(&notices);
    show_node(node, shown);
    if !shown {
        *opened = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    let params = FaucetParams::at(now - *opened.get_or_insert(now));
    if faucet.params != params {
        faucet.params = params;
    }
}

/// Hands the faucet's params to its material.
fn pour(
    faucet: Query<(&Faucet, &MaterialNode<FaucetMaterial>), Changed<Faucet>>,
    mut materials: ResMut<Assets<FaucetMaterial>>,
) {
    for (faucet, node) in &faucet {
        if let Some(mut material) = materials.get_mut(&node.0) {
            material.params = faucet.params;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::waterworks;
    use crate::ui::notices::NavNoticeUiPlugin;
    use crate::ui::notices::time_glass::TimeGlass;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    use timefly_core::deep_time::YearsBp;

    const FILL_S: f64 = waterworks::FILL_S as f64;

    #[test]
    fn the_lake_fills_once_then_overflows_for_good() {
        let at = |s| FaucetParams::at(s).pour;
        assert_eq!((at(0.0).x, at(0.0).w), (0.0, 0.0));
        let mut before = at(0.0);
        for tenth in 1..1_200 {
            let now = at(f64::from(tenth) / 10.0);
            assert!(now.x >= before.x && now.w >= before.w, "{before} {now}");
            // Nothing spills until the lake is full.
            assert!(now.w == 0.0 || now.x == 1.0, "{now}");
            before = now;
        }
        assert_eq!((at(FILL_S).x, at(FILL_S).w), (1.0, 0.0));
        for s in [60.0, 600.0] {
            assert_eq!((at(s).x, at(s).w), (1.0, (s - FILL_S) as f32));
        }
    }

    #[test]
    fn the_faucet_runs_for_late_water_only_and_starts_afresh_each_time() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, NavNoticeUiPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )));
        app.update();
        let state = |app: &mut App| {
            let world = app.world_mut();
            let (display, pour) = world
                .query::<(&Node, &Faucet)>()
                .single(world)
                .map(|(node, faucet)| (node.display, faucet.params.pour))
                .unwrap();
            let hourglass = world
                .query_filtered::<&Node, With<TimeGlass>>()
                .single(world)
                .unwrap()
                .display;
            (display, pour, hourglass)
        };
        let hold = |motion| NavigationNotices {
            motion,
            age: Some(YearsBp(0.)),
            ..default()
        };
        for _ in 0..2 {
            app.insert_resource(hold(ReconstructionMotion::LateWater));
            app.update();
            let (display, first, hourglass) = state(&mut app);
            assert_eq!((display, hourglass), (Display::Flex, Display::None));
            assert_eq!(first, FaucetParams::at(0.0).pour);
            app.update();
            let second = state(&mut app).1;
            assert_eq!(second, FaucetParams::at(0.5).pour);
            // The lake rises while the water runs, and the faucet has faded in.
            assert!(second.x > first.x && second.y > first.y);
            assert_eq!((first.z, second.z), (0.0, 1.0));
            for motion in [
                ReconstructionMotion::Dive,
                ReconstructionMotion::Hop,
                ReconstructionMotion::TimeTravelFrom(YearsBp(21_000.)),
            ] {
                app.insert_resource(hold(motion));
                app.update();
                assert_eq!(state(&mut app).0, Display::None, "{motion:?}");
            }
        }
        // Late water that is ready before the line shows never opens it.
        app.insert_resource(NavigationNotices {
            age: None,
            ..hold(ReconstructionMotion::LateWater)
        });
        app.update();
        assert_eq!(state(&mut app).0, Display::None);
    }
}
