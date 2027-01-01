//! What a desktop package asks at its first launch, once the globe is up: whether it may count how
//! it is played, and with the player's username and hostname (owner, 2026-12-28). Nothing is sent
//! before the answer (`crate::usage::native`), which is kept in the player's settings.
use bevy::prelude::*;

use super::status::status_message;
use super::{BlocksCamera, FullScreenOverlay, PANEL_COLOR, TEXT_COLOR};
use crate::scene::GlobeRenderStatus;
use crate::settings::{Settings, SettingsStore};
use crate::usage::Count;
use crate::usage::native::{Choice, Counter, startup_count};

const BUTTON: Color = Color::srgb(0.24, 0.24, 0.28);
/// The answers, all alike: none is the one to press.
pub const ANSWERS: [(&str, Choice); 3] = [
    ("Share my name", Choice::Named),
    ("Count without my name", Choice::Anonymous),
    ("Don\u{2019}t count", Choice::Off),
];

pub struct CountQuestionPlugin;

impl Plugin for CountQuestionPlugin {
    #[tracing::instrument(name = "CountQuestionPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (notice_globe, ask).run_if(resource_exists::<Counter>.and_then(globe_is_up)),
        );
    }
}

#[derive(Component)]
struct Question;

fn globe_is_up(status: Res<GlobeRenderStatus>) -> bool {
    status_message(&status).is_none()
}

/// On the web the page counts it, in `showGlobe`.
fn notice_globe(mut counts: MessageWriter<Count>, mut noticed: Local<bool>) {
    if !std::mem::replace(&mut *noticed, true) {
        counts.write(Count::new("loaded", "The globe is up"));
        counts.write_batch(startup_count());
    }
}

/// The question's text, with the name it would send.
pub fn question(player: &str) -> String {
    format!(
        "May Time Fly count how it is played?\n\n\
         It would tell its maker, through GoatCounter, that the game was started, how long that \
         took, for how long it is played, and which years, landmarks, animals, vehicles and natural \
         phenomena you come across. \
         As every website does, GoatCounter sees your internet address, and works out your country \
         from it.\n\n\
         If you share your name, it also tells that {player} played: your username and this \
         computer\u{2019}s name.\n\n\
         You can change your answer later: \u{201c}count\u{201d} in the game\u{2019}s settings.json."
    )
}

fn ask(mut commands: Commands, counter: Res<Counter>, asked: Query<(), With<Question>>) {
    if !counter.undecided() || !asked.is_empty() {
        return;
    }
    let text = question(counter.player());
    commands
        .spawn((
            Question,
            FullScreenOverlay,
            BlocksCamera,
            GlobalZIndex(900),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    max_width: px(600),
                    padding: UiRect::all(px(20)),
                    row_gap: px(16),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL_COLOR),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new(text),
                    TextFont::from_font_size(18.0),
                    TextColor(TEXT_COLOR),
                ));
                panel
                    .spawn(Node {
                        column_gap: px(10),
                        row_gap: px(10),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::End,
                        ..default()
                    })
                    .with_children(|row| {
                        for (label, choice) in ANSWERS {
                            row.spawn(answer_button(label, choice));
                        }
                    });
            });
        });
}

fn answer_button(label: &str, choice: Choice) -> impl Bundle {
    (
        bevy::ui_widgets::Button,
        Node {
            padding: UiRect::axes(px(14), px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(BUTTON),
        bevy::ui_widgets::observe(
            move |_: On<bevy::ui_widgets::Activate>,
                  mut counter: ResMut<Counter>,
                  mut settings: ResMut<Settings>,
                  store: Option<Res<SettingsStore>>,
                  questions: Query<Entity, With<Question>>,
                  mut commands: Commands| {
                info!(count = choice.word(), "usage: the player chose");
                counter.choose(choice);
                settings.count = Some(choice.word().into());
                if let Some(store) = store
                    && let Err(e) = store.save(&settings)
                {
                    warn!(settings = %store.describe(), error = %e, "usage: the choice was not saved");
                }
                for question in &questions {
                    commands.entity(question).despawn();
                }
            },
        ),
        children![(Text::new(label), TextColor(TEXT_COLOR))],
    )
}

#[cfg(test)]
mod tests {
    use bevy::ui_widgets::{Activate, Button};

    use super::*;

    fn game(store: &SettingsStore) -> (App, std::sync::mpsc::Receiver<String>) {
        let (counter, sent) = Counter::new(None, "ada@engine".into());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, CountQuestionPlugin))
            .add_message::<Count>()
            .insert_resource(counter)
            .insert_resource(store.clone())
            .insert_resource(GlobeRenderStatus::LoadingData)
            .init_resource::<Settings>();
        app.update();
        (app, sent)
    }

    fn buttons(app: &mut App) -> Vec<(Entity, String)> {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &Children), With<Button>>()
            .iter(world)
            .map(|(button, kids)| (button, world.get::<Text>(kids[0]).unwrap().0.clone()))
            .collect()
    }

    #[test]
    fn the_player_is_asked_once_the_globe_is_up_and_the_answer_is_kept() {
        for (label, choice) in ANSWERS {
            let dir = tempfile::tempdir().unwrap();
            let store = SettingsStore::File(dir.path().join("settings.json"));
            let (mut app, sent) = game(&store);
            assert_eq!(buttons(&mut app), [], "the globe is still loading");
            app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
            for _ in 0..2 {
                app.update();
                let noticed = app.world().resource::<Messages<Count>>().len();
                assert_eq!(noticed, 1, "once a launch");
            }
            let shown = buttons(&mut app);
            assert_eq!(shown.len(), ANSWERS.len(), "asked once");
            assert_eq!(sent.try_iter().count(), 0, "no answer yet");

            let (entity, _) = shown.into_iter().find(|(_, text)| text == label).unwrap();
            app.world_mut().trigger(Activate { entity });
            app.update();
            assert_eq!(buttons(&mut app), []);
            assert!(!app.world().resource::<Counter>().undecided());
            let named = sent
                .try_iter()
                .filter(|query| query.contains("ada"))
                .count();
            assert_eq!(named, usize::from(choice == Choice::Named), "{label}");
            let kept = store.load().unwrap().unwrap();
            assert_eq!(Choice::of(&kept), Some(choice));
        }
    }

    #[test]
    fn the_question_shows_the_name_it_would_send() {
        assert!(question("ada@engine").contains("ada@engine"));
    }
}
