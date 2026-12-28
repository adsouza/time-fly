use super::*;
use crate::session::snapshot::link::decode;
use crate::ui::copyable::TestClipboard;

fn page(query: &str) -> PageAddress {
    PageAddress {
        base: "https://example.com/play/".to_string(),
        query: query.to_string(),
    }
}

#[test]
fn a_link_keeps_the_scene_and_not_the_players_settings() {
    let link = |query| page(query).linking_to("CODE").text();
    assert_eq!(link(""), "https://example.com/play/?view=CODE");
    assert_eq!(
        link("?controls=minecraft&night&ambient=off&no-dunes&worker=0"),
        "https://example.com/play/?night&no-dunes&view=CODE"
    );
    // Sharing on from a shared view names one view.
    assert_eq!(link("?view=OLD"), "https://example.com/play/?view=CODE");
}

#[test]
fn a_view_leaves_the_address_alone_otherwise() {
    for (query, left) in [
        ("", ""),
        ("?view=CODE", ""),
        ("?view", ""),
        ("?worker=0&view=CODE&night", "?worker=0&night"),
        ("?viewer=1", "?viewer=1"),
    ] {
        assert_eq!(page(query).without_view().query, left, "{query}");
    }
}

#[test]
fn a_forgotten_parameter_leaves_the_address() {
    let mut share = SharePage(Some(page("?controls=minecraft&night")));
    share.forget("controls");
    assert_eq!(share, SharePage(Some(page("?night"))));
    share.forget("controls");
    assert_eq!(share, SharePage(Some(page("?night"))));
    SharePage(None).forget("controls");
}

#[test]
fn an_opened_view_is_followed_until_the_flight_is_the_players_own() {
    use Opening::*;
    use RestoreStage::*;
    for (now, stage, held, updated, next) in [
        (Underway, WaitGlobe, false, false, (Underway, None)),
        (Underway, Requested, false, true, (Underway, None)),
        (Underway, Placed, true, false, (Held, None)),
        (Underway, Placed, true, true, (Held, Some(UPDATED_TEXT))),
        (Underway, Placed, false, true, (Over, Some(CHANGED_TEXT))),
        (Underway, GaveUp, false, false, (Over, Some(FAILED_TEXT))),
        (Underway, Cancelled, false, false, (Over, None)),
        (Held, Placed, true, true, (Held, None)),
        (Held, Placed, false, true, (Over, None)),
        (Over, Placed, false, true, (Over, None)),
    ] {
        assert_eq!(
            opening_step(now, stage, held, updated),
            next,
            "{now:?} {stage:?} {held} {updated}"
        );
    }
}

/// The picture and the clipboard answer in either order; a new shot drops the last one's lines.
#[test]
fn the_toast_says_what_became_of_the_link_and_the_picture() {
    let both = "Link to this view copied\nScreenshot downloaded: a.png";
    let picture = || "Screenshot downloaded: a.png".to_string();
    let mut toast = ShotToast::default();
    toast.show_link(COPIED_TEXT, 1.0);
    assert_eq!(toast.text(), COPIED_TEXT);
    toast.show_picture(picture(), 2.0);
    assert_eq!(toast.text(), both);
    toast.clear();
    assert_eq!(toast, ShotToast::default());
    toast.show_picture(picture(), 1.0);
    toast.show_link(COPIED_TEXT, 2.0);
    assert_eq!(toast.text(), both);
    // Any other message stands alone.
    toast.show(CHANGED_TEXT.to_string(), 3.0);
    assert_eq!(toast.text(), CHANGED_TEXT);
}

mod apps {
    use std::time::Duration;

    use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
    use bevy::render::view::screenshot::Screenshot;
    use bevy::time::TimeUpdateStrategy;
    use timefly_core::deep_time::YearsBp;

    use super::*;
    use crate::diagnostics::DiagnosticsContext;
    use crate::fly_camera::{FlyChase, FlyState};
    use crate::globe_flight::{GlobeFlightPlugin, GlobeFlightState, GlobeLook};
    use crate::scene::GlobeCamera;
    use crate::session::snapshot::ShotRestorePlugin;
    use crate::time::GlobeTime;
    use crate::ui::bug_shot::ShotFolder;
    use crate::ui::{BlocksCamera, CORNER_BUTTON_PX, CORNER_GAP_PX, GUTTER_PX};

    /// The globe's flight and HUD in a page at `query`, at 60 fps.
    fn game(query: &str) -> App {
        game_in(SharePage(Some(page(query))))
    }

    /// The same on the desktop, where there is no page.
    fn desktop_game() -> App {
        game_in(SharePage(None))
    }

    fn game_in(share: SharePage) -> App {
        let desktop = share.0.is_none();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
                16_667,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<DiagnosticsContext>()
            .init_resource::<GlobeTime>()
            .init_resource::<FlyState>()
            .init_resource::<FlyChase>()
            .insert_resource(share)
            // The desktop's sidecars, which these tests ask for too, stay out of the player's.
            .insert_resource(ShotFolder(Some(
                std::env::temp_dir().join(format!("timefly-share-{}", std::process::id())),
            )))
            .add_plugins((
                GlobeFlightPlugin,
                ShotRestorePlugin,
                crate::ui::altitude::AltitudeOverlayPlugin,
                crate::ui::position::PositionOverlayPlugin,
                crate::ui::bug_shot::BugShotPlugin,
                ShareLinkPlugin { desktop },
            ));
        app.world_mut().spawn((
            GlobeCamera,
            Camera::default(),
            Projection::Perspective(PerspectiveProjection::default()),
            Transform::default(),
        ));
        app
    }

    fn address(app: &App) -> String {
        app.world()
            .resource::<SharePage>()
            .0
            .as_ref()
            .unwrap()
            .text()
    }

    fn toast(app: &App) -> String {
        app.world().resource::<ShotToast>().text()
    }

    fn view_on_screen(app: &mut App) -> (GlobeFlightState, f64, YearsBp, Transform) {
        let world = app.world_mut();
        let camera = *world
            .query_filtered::<&Transform, With<GlobeCamera>>()
            .single(world)
            .unwrap();
        (
            GlobeFlightState(world.resource::<GlobeFlightState>().0),
            world.resource::<GlobeLook>().offset_deg,
            world.resource::<GlobeTime>().years(),
            camera,
        )
    }

    /// One player's screen, copied as a link and opened in another's browser.
    #[test]
    fn a_copied_link_opens_the_same_view_in_another_game() {
        let mut sender = game("?controls=minecraft&night");
        sender.insert_resource(GlobeTime::at(YearsBp(66.0e6)));
        {
            let mut flight = sender.world_mut().resource_mut::<GlobeFlightState>();
            flight.0 = timefly_core::flight::globe::GlobeFlight::start(-33.9123, 151.1987);
            flight.0.altitude_km = 2_345.678;
        }
        sender.world_mut().resource_mut::<GlobeLook>().offset_deg = 4.5;
        for _ in 0..240 {
            sender.update();
        }
        sender.world_mut().write_message(ShotRequested);
        sender.update();
        let link = sender.world().resource::<TestClipboard>().0.clone();
        assert!(
            link.starts_with("https://example.com/play/?night&view="),
            "{link}"
        );
        assert_eq!(toast(&sender), COPIED_TEXT);
        // The picture is asked for too, and the link is copied once.
        let world = sender.world_mut();
        let screenshots = world.query::<&Screenshot>().iter(world).count();
        assert_eq!(screenshots, 1);
        world.resource_mut::<TestClipboard>().0.clear();
        sender.update();
        assert_eq!(sender.world().resource::<TestClipboard>().0, "");
        // Copying changes neither the sender's address nor their flight.
        assert_eq!(
            address(&sender),
            "https://example.com/play/?controls=minecraft&night"
        );
        let sent = view_on_screen(&mut sender);

        let query = &link[link.find('?').unwrap()..];
        let mut reader = game(query);
        let args = crate::args::parse_query_args(query);
        let view = decode(args.view.as_deref().unwrap()).unwrap();
        reader
            .insert_resource(ShotRestore::shared(view))
            .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        for _ in 0..30 {
            reader.update();
        }
        let seen = view_on_screen(&mut reader);
        assert_eq!(seen.0.0, sent.0.0);
        assert_eq!((seen.1, seen.2, seen.3), (sent.1, sent.2, sent.3));
        // Only looked at, the address still names the view: a reload shows it again.
        assert_eq!(address(&reader), link);
        // A modifier alone starts a shortcut of the browser's, such as copying the address.
        reader
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::SuperLeft);
        reader.update();
        assert_eq!(address(&reader), link);
        // The player's first input makes the flight their own, and a reload resumes that.
        reader
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowLeft);
        reader.update();
        assert_eq!(address(&reader), "https://example.com/play/?night");
        assert_eq!(toast(&reader), "");
    }

    /// The desktop's button copies a link to the web game and takes no picture.
    #[test]
    fn the_desktops_link_opens_its_view_in_the_web_game() {
        let mut app = desktop_game();
        app.insert_resource(GlobeTime::at(YearsBp(66.0e6)));
        {
            let mut flight = app.world_mut().resource_mut::<GlobeFlightState>();
            flight.0 = timefly_core::flight::globe::GlobeFlight::start(-33.9123, 151.1987);
            flight.0.altitude_km = 2_345.678;
        }
        app.world_mut().resource_mut::<GlobeLook>().offset_deg = 4.5;
        for _ in 0..240 {
            app.update();
        }
        app.world_mut().write_message(LinkRequested);
        app.update();
        let link = app.world().resource::<TestClipboard>().0.clone();
        assert!(link.starts_with("https://tf.adsouza.net/?view="), "{link}");
        assert_eq!(toast(&app), COPIED_TEXT);
        let world = app.world_mut();
        assert_eq!(world.query::<&Screenshot>().iter(world).count(), 0);
        assert_eq!(world.resource::<LastShot>(), &LastShot::default());

        let sent = view_on_screen(&mut app);
        let mut reader = game(&link[link.find('?').unwrap()..]);
        reader
            .insert_resource(ShotRestore::shared(decode(&link).unwrap()))
            .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        for _ in 0..30 {
            reader.update();
        }
        let seen = view_on_screen(&mut reader);
        assert_eq!(seen.0.0, sent.0.0);
        assert_eq!((seen.1, seen.2, seen.3), (sent.1, sent.2, sent.3));
    }

    #[test]
    fn the_desktops_link_keeps_the_scene_it_was_launched_with() {
        let mut app = desktop_game();
        app.insert_resource(NightPreview)
            .insert_resource(TerrainOptions { dunes: false });
        app.update();
        app.update();
        app.world_mut().write_message(LinkRequested);
        app.update();
        let link = &app.world().resource::<TestClipboard>().0;
        assert!(
            link.starts_with("https://tf.adsouza.net/?night&no-dunes&view="),
            "{link}"
        );
    }

    #[test]
    fn the_desktop_says_when_there_is_no_link() {
        let mut app = desktop_game();
        app.update();
        // Nothing on screen, as inside the cloud.
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<GlobeCamera>>()
            .single(world)
            .unwrap();
        world.despawn(camera);
        world.write_message(LinkRequested);
        app.update();
        assert_eq!(toast(&app), NOTHING_TO_SHARE_TEXT);
        assert_eq!(app.world().resource::<TestClipboard>().0, "");

        // Each copy drops what was said before it.
        app.world_mut().resource_mut::<ShotToast>().clear();
        app.world_mut().resource_mut::<Sharing>().0 = Some((
            PageAddress::web_game(&[]),
            Write::Done(Err("no clipboard".to_string())),
        ));
        app.update();
        assert_eq!(toast(&app), NOT_COPIED_TEXT);
        assert_eq!(app.world().resource::<SharePage>(), &SharePage(None));
    }

    /// The bug shot's button keeps the corner; the link's is the next one in.
    #[test]
    fn the_desktops_button_sits_left_of_the_bug_shots() {
        let mut app = desktop_game();
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<(Entity, &Node), With<ShareButton>>();
        let (button, node) = q.single(world).unwrap();
        assert_eq!(
            (node.top, node.right),
            (
                px(GUTTER_PX),
                px(GUTTER_PX + CORNER_BUTTON_PX.x + CORNER_GAP_PX)
            )
        );
        assert!(
            world
                .get::<bevy::ecs::observer::ObservedBy>(button)
                .is_some_and(|o| !o.get().is_empty()),
            "the click observer"
        );
    }

    #[test]
    fn a_refused_clipboard_leaves_the_link_in_the_address_bar() {
        let mut app = game("");
        app.update();
        let link = page("").linking_to("CODE");
        app.world_mut().resource_mut::<Sharing>().0 = Some((
            link.clone(),
            Write::Done(Err("NotAllowedError".to_string())),
        ));
        app.update();
        assert_eq!(address(&app), link.text());
        assert_eq!(toast(&app), REFUSED_TEXT);
        assert!(app.world().resource::<Sharing>().0.is_none());
    }

    /// A bad link is reported once the globe is up, not under the loading screen.
    #[test]
    fn an_unreadable_link_is_reported_over_the_globe() {
        let mut app = game("?view=nonsense");
        app.insert_resource(GlobeRenderStatus::PreparingGpu)
            .insert_resource(UnreadableLink(LinkError::Damaged));
        app.update();
        assert_eq!(toast(&app), "");
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        app.update();
        app.update();
        assert_eq!(toast(&app), unreadable_text(&LinkError::Damaged));
        assert_eq!(address(&app), "https://example.com/play/");
        assert!(app.world().get_resource::<UnreadableLink>().is_none());
    }

    #[test]
    fn the_button_sits_in_the_bug_shot_buttons_corner() {
        let mut app = game("");
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<(Entity, &Node, Has<BlocksCamera>), With<ShareButton>>();
        let (button, node, blocks) = q.single(world).unwrap();
        assert_eq!((node.top, node.right), (px(GUTTER_PX), px(GUTTER_PX)));
        assert_eq!(
            (node.width, node.height),
            (px(CORNER_BUTTON_PX.x), px(CORNER_BUTTON_PX.y))
        );
        assert!(blocks, "the button keeps the pointer from the camera");
        assert!(
            world
                .get::<bevy::ecs::observer::ObservedBy>(button)
                .is_some_and(|o| !o.get().is_empty()),
            "the click observer"
        );
    }
}
