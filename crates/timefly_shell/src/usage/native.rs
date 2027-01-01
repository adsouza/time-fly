//! Counts how the packaged desktop game is played, in the same GoatCounter site as the web game
//! (owner, 2026-12-28). Nothing is sent until the player has answered the question the game asks at
//! its first launch (`timefly_ui::ui::count_question`), and their username and hostname only if
//! they said so. The answer is `"count"` in their settings.
//!
//! Only the packages count (`TIMEFLY_COUNT_USAGE` in their workflows): no local build, test or tool.
use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{Count, Noticing};
use crate::settings::Settings;

const ENDPOINT: &str = "https://okamuza.goatcounter.com/count";
/// It takes 4 counts a second from one address.
const APART: Duration = Duration::from_millis(400);

/// The playing times that are counted as they are reached; the web page's are the same.
const PLAYED_MIN: [u64; 7] = [3, 5, 10, 15, 20, 30, 45];
/// A startup time is counted under the two of these seconds that it lies between; the web page's are
/// the same.
const STARTUP_S: [u64; 10] = [2, 5, 10, 15, 20, 30, 45, 60, 120, 300];
/// A game nobody has touched for this long has been left standing.
const AWAY_AFTER: Duration = Duration::from_mins(5);
/// The most one frame adds to the playing time, so a computer that slept has not played.
const LONGEST_FRAME: Duration = Duration::from_secs(1);

/// Whether this build may count: one a packaging workflow made, with the network allowed.
pub fn counts() -> bool {
    option_env!("TIMEFLY_COUNT_USAGE").is_some_and(|v| !v.is_empty())
        && !crate::downloads::offline()
}

/// When the program was started, while that is still worth counting.
static LAUNCHED: Mutex<Option<Instant>> = Mutex::new(None);

/// Starts the clock for [`startup_count`]: the first thing a launch does.
pub fn launched() {
    *LAUNCHED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
}

/// Leaves this launch's time out: it waits for the world's data to download.
pub fn launch_waits() {
    *LAUNCHED.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// What to count for the time from the launch until now, when the globe is up.
pub fn startup_count() -> Option<Count> {
    let launched = *LAUNCHED.lock().unwrap_or_else(PoisonError::into_inner);
    Some(startup_time(launched?.elapsed()))
}

fn startup_time(took: Duration) -> Count {
    let at = STARTUP_S.partition_point(|&limit| Duration::from_secs(limit) <= took);
    let between = match at {
        0 => format!("under {} s", STARTUP_S[0]),
        _ if at == STARTUP_S.len() => format!("over {} s", STARTUP_S[at - 1]),
        _ => format!("{}-{} s", STARTUP_S[at - 1], STARTUP_S[at]),
    };
    Count::new(
        format!("startup-{}", between.replace(' ', "-")),
        format!("Globe up in {between}"),
    )
}

/// What the player lets the game count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Off,
    /// What is done in the game, and not by whom.
    Anonymous,
    /// That, and that this user of this computer played.
    Named,
}

impl Choice {
    /// The word for it in the settings.
    pub fn word(self) -> &'static str {
        match self {
            Choice::Off => "off",
            Choice::Anonymous => "anonymous",
            Choice::Named => "named",
        }
    }

    /// The settings' choice, or `None` when the player has not been asked. A word this build does
    /// not know may be a mistyped "off", so it counts nothing.
    pub fn of(settings: &Settings) -> Option<Choice> {
        let word = settings.count.as_ref()?.trim().to_ascii_lowercase();
        let known = [Choice::Anonymous, Choice::Named];
        Some(
            known
                .into_iter()
                .find(|c| c.word() == word)
                .unwrap_or(Choice::Off),
        )
    }
}

/// Who plays, as "username@hostname", for a player who shares it.
pub fn player() -> String {
    let user = ["USER", "LOGNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|user| !user.is_empty()));
    let host = gethostname::gethostname().to_string_lossy().into_owned();
    named(user.as_deref().unwrap_or("unknown"), &host)
}

fn named(user: &str, host: &str) -> String {
    format!("{user}@{}", host.strip_suffix(".local").unwrap_or(host))
}

/// "mac" or "linux", which starts the path of what each platform counts for itself.
fn platform() -> (&'static str, &'static str) {
    match std::env::consts::OS {
        "macos" => ("mac", "Mac"),
        "linux" => ("linux", "Linux"),
        other => (other, other),
    }
}

/// Sends each count once, and none before the player has chosen.
#[derive(Resource)]
pub struct Counter {
    choice: Option<Choice>,
    player: String,
    seen: HashSet<String>,
    /// What happened before the player chose.
    held: Vec<Count>,
    out: Sender<String>,
}

impl Counter {
    /// A counter that starts with the settings' `choice`, and what it sends.
    pub fn new(choice: Option<Choice>, player: String) -> (Counter, Receiver<String>) {
        let (out, queries) = channel();
        let mut counter = Counter {
            choice: None,
            player,
            seen: HashSet::new(),
            held: Vec::new(),
            out,
        };
        if let Some(choice) = choice {
            counter.choose(choice);
        }
        (counter, queries)
    }

    /// Whether the player still has to be asked.
    pub fn undecided(&self) -> bool {
        self.choice.is_none()
    }

    /// The name that [`Choice::Named`] sends.
    pub fn player(&self) -> &str {
        &self.player
    }

    /// Takes the player's choice: counts this launch and what has happened in it, or forgets it.
    pub fn choose(&mut self, choice: Choice) {
        self.choice = Some(choice);
        let held = std::mem::take(&mut self.held);
        if choice == Choice::Off {
            return;
        }
        let (path, name) = platform();
        self.send(&format!("/{path}"), &format!("Time Fly for {name}"), false);
        if choice == Choice::Named {
            let player = self.player.clone();
            self.send(&format!("player/{player}"), &player, true);
        }
        for count in held {
            self.send(&count.id, &count.name, true);
        }
    }

    /// Counts a thing the first time it happens in this launch.
    fn count(&mut self, Count { id, name }: &Count) {
        // A landmark is the same one on every platform; a dive says how each is played.
        let id = if id.contains('/') {
            id.clone()
        } else {
            format!("{}/{id}", platform().0)
        };
        if self.choice == Some(Choice::Off) || !self.seen.insert(id.clone()) {
            return;
        }
        if self.undecided() {
            self.held.push(Count::new(id, name));
        } else {
            self.send(&id, name, true);
        }
    }

    fn send(&self, path: &str, title: &str, event: bool) {
        let mut query = format!("p={}&t={}", escaped(path), escaped(title));
        if event {
            query.push_str("&e=true");
        }
        // The other end is gone only when the game ends.
        let _ = self.out.send(query);
    }
}

/// `text` as a value in a query string.
fn escaped(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The program and its platform, which GoatCounter lists among the browsers and systems. It would
/// take ureq's own for a robot's.
fn user_agent() -> String {
    let system = match std::env::consts::OS {
        "macos" => "Macintosh; Intel Mac OS X",
        _ => "X11; Linux",
    };
    format!("TimeFly/{} ({system})", env!("CARGO_PKG_VERSION"))
}

/// Sends the queries one after the other until the game ends. One that fails is lost: the game goes
/// on uncounted.
fn send_all(queries: &Receiver<String>, agent: &ureq::Agent, endpoint: &str, apart: Duration) {
    let user_agent = user_agent();
    for query in queries {
        send(agent, &format!("{endpoint}?{query}"), &user_agent);
        std::thread::sleep(apart);
    }
}

/// Sends one count. The log leaves the address out, which can hold the player's name.
#[tracing::instrument(level = "debug", skip_all)]
fn send(agent: &ureq::Agent, address: &str, user_agent: &str) {
    match agent.get(address).header("User-Agent", user_agent).call() {
        Ok(answer) if answer.status().is_success() => {}
        Ok(answer) => debug!(status = %answer.status(), "usage: not counted"),
        Err(error) => debug!(%error, "usage: not counted"),
    }
}

/// The player's first input and the time they play from then on.
#[derive(Default)]
pub struct Play {
    touched_at: Option<Duration>,
    played: Duration,
    reached: usize,
}

impl Play {
    /// What there is to count at `now`, `passed` after the last frame.
    fn frame(
        &mut self,
        now: Duration,
        passed: Duration,
        touched: bool,
        focused: bool,
    ) -> Option<Count> {
        let started = touched && self.touched_at.is_none();
        if touched {
            self.touched_at = Some(now);
        }
        if started {
            return Some(Count::new("playing", "Started to play"));
        }
        if !focused || now - self.touched_at? > AWAY_AFTER {
            return None;
        }
        self.played += passed.min(LONGEST_FRAME);
        let minutes = *PLAYED_MIN.get(self.reached)?;
        (self.played >= Duration::from_mins(minutes)).then(|| {
            self.reached += 1;
            Count::new(
                format!("played-{minutes}-min"),
                format!("Played for {minutes} min"),
            )
        })
    }
}

/// Whether the player pressed a key or button or scrolled. Modifiers are pressed on the way to
/// another window too.
fn touched(
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheel: MessageReader<MouseWheel>,
) -> bool {
    let key = keys.read().any(|key| {
        key.state == ButtonState::Pressed
            && !matches!(
                key.logical_key,
                Key::Alt | Key::Control | Key::Super | Key::Meta | Key::Shift
            )
    });
    let button = buttons
        .read()
        .any(|button| button.state == ButtonState::Pressed);
    let scrolled = !wheel.is_empty();
    // The rest of this frame's are the same touch.
    keys.clear();
    buttons.clear();
    wheel.clear();
    key || button || scrolled
}

fn watch_play(
    In(touched): In<bool>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    counter: Res<Counter>,
    mut play: Local<Play>,
    mut counts: MessageWriter<Count>,
) {
    // The click that answers the question isn't play yet.
    if counter.undecided() {
        return;
    }
    let focused = windows.iter().any(|window| window.focused);
    if let Some(count) = play.frame(time.elapsed(), time.delta(), touched, focused) {
        counts.write(count);
    }
}

/// Counts what [`super::UsagePlugin`] notices, the player's first input and their playing time.
pub struct NativeUsagePlugin {
    pub choice: Option<Choice>,
}

impl Plugin for NativeUsagePlugin {
    #[tracing::instrument(name = "NativeUsagePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let (counter, queries) = Counter::new(self.choice, player());
        let agent: ureq::Agent = crate::downloads::agent_config()
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into();
        let thread = std::thread::Builder::new()
            .name("usage".into())
            .spawn(move || send_all(&queries, &agent, ENDPOINT, APART));
        if let Err(error) = thread {
            warn!(%error, "usage: nothing is counted");
            return;
        }
        app.insert_resource(counter);
        add_systems(app);
    }
}

fn add_systems(app: &mut App) {
    app.add_systems(
        Last,
        (
            touched.pipe(watch_play).in_set(Noticing),
            (|mut counts: MessageReader<Count>, mut counter: ResMut<Counter>| {
                for count in counts.read() {
                    counter.count(count);
                }
            })
            .after(Noticing),
        ),
    );
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use super::*;

    fn sent(queries: &Receiver<String>) -> Vec<String> {
        queries.try_iter().collect()
    }

    fn counter(choice: Option<Choice>) -> (Counter, Receiver<String>) {
        Counter::new(choice, named("ada", "engine.local"))
    }

    #[test]
    fn nothing_is_sent_before_the_player_chooses() {
        let here = platform().0;
        let visit = format!("p=%2F{here}&t=Time%20Fly%20for%20{}", platform().1);
        let globe = Count::new("loaded", "The globe is up");
        let (mut asked, queries) = counter(None);
        asked.count(&globe);
        asked.count(&globe);
        assert_eq!(sent(&queries), [""; 0]);
        asked.choose(Choice::Anonymous);
        let loaded = format!("p={here}%2Floaded&t=The%20globe%20is%20up&e=true");
        assert_eq!(sent(&queries), [visit.clone(), loaded]);
        asked.count(&globe);
        asked.count(&Count::new("animal/lion", "Lion"));
        assert_eq!(sent(&queries), ["p=animal%2Flion&t=Lion&e=true"]);

        let (mut refused, queries) = counter(None);
        refused.count(&globe);
        refused.choose(Choice::Off);
        refused.count(&Count::new("animal/lion", "Lion"));
        assert_eq!(sent(&queries), [""; 0]);
    }

    #[test]
    fn only_a_player_who_shares_their_name_is_named() {
        let has_name = |choice| {
            let (mut counter, queries) = counter(Some(choice));
            counter.count(&Count::new("dived", "Dived into a region"));
            sent(&queries)
                .iter()
                .any(|query| query.contains("ada") || query.contains("engine"))
        };
        assert!(!has_name(Choice::Off));
        assert!(!has_name(Choice::Anonymous));
        assert!(has_name(Choice::Named));
        let (_counter, queries) = counter(Some(Choice::Named));
        assert_eq!(
            sent(&queries)[1],
            "p=player%2Fada%40engine&t=ada%40engine&e=true"
        );
    }

    #[test]
    fn the_settings_hold_the_choice() {
        let of = |text: &str| Choice::of(&Settings::parse(text).unwrap());
        assert_eq!(of("{}"), None);
        for choice in [Choice::Off, Choice::Anonymous, Choice::Named] {
            let settings = Settings {
                count: Some(choice.word().into()),
                ..default()
            };
            assert_eq!(of(&settings.to_json()), Some(choice));
        }
        assert_eq!(of(r#"{"count": " Named "}"#), Some(Choice::Named));
        assert_eq!(
            of(r#"{"count": "of"}"#),
            Some(Choice::Off),
            "a slip never counts"
        );
    }

    #[test]
    fn playing_time_needs_a_player() {
        let second = Duration::from_secs(1);
        let mut play = Play::default();
        let mut now = Duration::ZERO;
        let mut run = |play: &mut Play, seconds: u64, touched: bool, focused: bool| {
            let mut found = Vec::new();
            for _ in 0..seconds {
                now += second;
                found.extend(
                    play.frame(now, second, touched, focused)
                        .map(|count| count.id),
                );
            }
            found
        };
        assert_eq!(
            run(&mut play, 600, false, true),
            [""; 0],
            "nobody has touched it"
        );
        assert_eq!(run(&mut play, 1, true, true), ["playing"]);
        assert_eq!(run(&mut play, 600, false, false), [""; 0], "another window");
        assert_eq!(run(&mut play, 1, true, true), [""; 0]);
        assert_eq!(
            run(&mut play, 3600, false, true),
            ["played-3-min", "played-5-min"],
            "left standing"
        );
        let rest = [
            "played-10-min",
            "played-15-min",
            "played-20-min",
            "played-30-min",
            "played-45-min",
        ];
        assert_eq!(run(&mut play, 7200, true, true), rest);
    }

    #[test]
    fn a_computer_that_slept_has_not_played() {
        let mut play = Play::default();
        let hour = Duration::from_hours(1);
        assert!(
            play.frame(Duration::ZERO, Duration::ZERO, true, true)
                .is_some()
        );
        assert_eq!(play.frame(hour, hour, true, true), None);
        assert_eq!(play.played, LONGEST_FRAME);
    }

    #[test]
    fn a_startup_time_is_counted_between_two_marks() {
        let id = |ms| startup_time(Duration::from_millis(ms)).id;
        assert_eq!(id(1_999), "startup-under-2-s");
        assert_eq!(id(2_000), "startup-2-5-s");
        assert_eq!(id(119_000), "startup-60-120-s");
        assert_eq!(id(300_000), "startup-over-300-s");
        assert_eq!(startup_count(), None, "no launch to time");
    }

    #[test]
    fn the_web_page_counts_the_same_minutes() {
        let page = include_str!("../../../../packaging/web/usage.js");
        assert!(page.contains(&format!("const PLAYED_MIN = {PLAYED_MIN:?};")));
        assert!(page.contains(&format!("const STARTUP_S = {STARTUP_S:?};")));
        assert!(page.contains(&format!("const ENDPOINT = {ENDPOINT:?};")));
    }

    #[test]
    fn the_counts_go_out_one_by_one_past_a_failure() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}/count", server.local_addr().unwrap());
        let (counter, queries) = counter(None);
        counter.send("/first", "First", false);
        counter.send("second", "é", true);
        drop(counter);
        let sender = std::thread::spawn(move || {
            let agent = ureq::Agent::config_builder()
                .http_status_as_error(false)
                .max_idle_connections(0)
                .build()
                .into();
            send_all(&queries, &agent, &endpoint, Duration::ZERO);
        });
        let mut asked = Vec::new();
        for answer in ["500 No", "200 OK"] {
            let (mut stream, _) = server.accept().unwrap();
            let lines: Vec<String> = BufReader::new(&stream)
                .lines()
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
                .collect();
            assert!(
                lines
                    .iter()
                    .any(|l| l.to_lowercase().starts_with("user-agent: timefly/"))
            );
            asked.push(lines[0].clone());
            write!(
                stream,
                "HTTP/1.1 {answer}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
        }
        sender.join().unwrap();
        assert_eq!(
            asked,
            [
                "GET /count?p=%2Ffirst&t=First HTTP/1.1",
                "GET /count?p=second&t=%C3%A9&e=true HTTP/1.1"
            ]
        );
    }
}
