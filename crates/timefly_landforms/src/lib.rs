//! The moving parts of the land near the fly: the plumes, lava and geysers of volcanoes, and the
//! great waterfalls. The ground they stand on is the shell's `terrain`. Nothing but the game
//! itself imports them.

#[cfg(test)]
pub(crate) use timefly_shell::region;
pub(crate) use timefly_shell::{
    application, audio, fly_camera, landmarks, night, scatter, scene, spotting, terrain,
};

pub mod volcano;
pub mod waterfalls;
