//! What is printed on the newspapers and books that people hold
//! ([`timefly_core::settlement::city::newspapers`], [`timefly_core::settlement::city::books`]).
//! Whatever draws one marks its words or its cover with the sheet they are on; the settlements,
//! which letter signs, print that sheet and lay it on them.

use bevy::prelude::*;
use timefly_core::settlement::city::books::Print;

/// A mesh of a newspaper's names and headlines or of a book's cover, placed on its sheet. Until
/// that is printed it is blank paper.
#[derive(Component, Clone, Copy, Debug)]
pub struct PrintedPage(pub Print);
