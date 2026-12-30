//! The words on the newspapers that people hold
//! ([`timefly_core::settlement::city::newspapers`]). Whatever draws a paper marks its words as a
//! press's; the settlements, which letter signs, print that press's sheet and lay it on them.

use bevy::prelude::*;
use timefly_core::settlement::city::street_signs::StreetVoice;

/// A mesh of a newspaper's names and headlines, placed on its press's sheet. Until that is printed
/// it is blank paper.
#[derive(Component, Clone, Copy, Debug)]
pub struct NewsPage(pub StreetVoice);
