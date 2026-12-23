//! Whether a shown message has the keyboard: the flight keys, the credits' and the sound's all
//! leave it to them.

use bevy::ecs::system::SystemParam;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;

/// Marks a message whose text can be selected and copied. While one has `InputFocus`, the flight
/// keys do nothing.
#[derive(Component)]
pub struct CopyableMessage;

/// Flight controls and the shortcut keys yield to a focused message while it is shown.
#[derive(SystemParam)]
pub(crate) struct MessageFocus<'w, 's> {
    input_focus: Option<Res<'w, InputFocus>>,
    copyable: Query<'w, 's, (), With<CopyableMessage>>,
    nodes: Query<'w, 's, (&'static Node, Option<&'static ChildOf>)>,
}

impl MessageFocus<'_, '_> {
    pub(crate) fn shown_message_has_focus(&self) -> bool {
        self.input_focus
            .as_ref()
            .and_then(|focus| focus.get())
            .is_some_and(|entity| self.copyable.contains(entity) && self.shown(entity))
    }

    /// Whether no node from `entity` up to its root is `Display::None`.
    fn shown(&self, entity: Entity) -> bool {
        let mut next = Some(entity);
        while let Some(entity) = next {
            let Ok((node, parent)) = self.nodes.get(entity) else {
                return true;
            };
            if node.display == Display::None {
                return false;
            }
            next = parent.map(ChildOf::parent);
        }
        true
    }
}
