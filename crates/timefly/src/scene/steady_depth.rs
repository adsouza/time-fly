//! One depth for what the region camera draws twice.
//!
//! The camera's depth prepass is for the plants, but Bevy draws every standard material in it: birds,
//! farm animals, boats, props and landmarks. Their colour is then drawn only where it is no farther
//! than the depth already there, so both passes must place a vertex alike to the bit. Two shaders
//! promise that only where the position is `@invariant`, which Bevy's are not, and in Safari parts of
//! the animals came and went from frame to frame.

use bevy::prelude::*;
use bevy::shader::Source;

/// Bevy's shaders that hold the vertex output of the two passes, by the end of their asset paths.
const TWO_PASSES: [&str; 2] = ["prepass/io.wesl", "render/forward_io.wesl"];
/// The position in them.
const POSITION: &str = "@builtin(position) position:";

/// Marks the position in Bevy's two passes as the same.
pub struct SteadyDepthPlugin;

impl Plugin for SteadyDepthPlugin {
    #[tracing::instrument(name = "SteadyDepthPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // The renderer first sees a shader at the end of the frame in which it loads.
        app.add_systems(Update, steady_positions);
    }
}

/// Marks each of the two once it has loaded, then rests.
fn steady_positions(mut shaders: ResMut<Assets<Shader>>, mut marked: Local<usize>) {
    if *marked == TWO_PASSES.len() {
        return;
    }
    let found: Vec<_> = shaders
        .iter()
        .filter_map(|(id, shader)| Some((id, steady(shader)?)))
        .collect();
    for (id, source) in found {
        if let Some(mut shader) = shaders.get_mut(id) {
            shader.source = Source::Wesl(source.into());
            *marked += 1;
        }
    }
}

/// `shader` with its position marked, if it is one of the two and isn't marked yet.
fn steady(shader: &Shader) -> Option<String> {
    let path = shader.path.replace('\\', "/");
    if !TWO_PASSES.iter().any(|end| path.ends_with(end)) {
        return None;
    }
    let Source::Wesl(source) = &shader.source else {
        return None;
    };
    let marked = format!("@invariant {POSITION}");
    (!source.contains(&marked) && source.contains(POSITION))
        .then(|| source.replace(POSITION, &marked))
}
