//! The clawing grizzly's bark scratching; where it rears is [`timefly_wildlife::bears`].
use super::*;
pub(crate) use timefly_wildlife::bears::*;

/// Plays the bark scratching under each stroke of a clawing bear's paws.
pub(super) fn scratch(
    time: Res<Time>,
    paws: Query<&Pose>,
    mut sounds: MessageWriter<crate::audio::SoundAt>,
) {
    let clock = time.elapsed_secs();
    let before = clock - time.delta_secs();
    for pose in &paws {
        if let Motion::Claw(_, offset) = pose.motion
            && modern::rake_began(before, clock, pose.phase, offset)
        {
            sounds.write(crate::audio::SoundAt {
                voice: crate::audio::Voice::of(crate::audio::Cue::BarkScratch),
                at_m: pose.at,
            });
        }
    }
}
