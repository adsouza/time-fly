use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        // Raschdorff's cathedral (1905) under a 114 m dome until the fire of 1944; the dome
        // stood burnt out under an emergency roof until the restoration (1975-1993) rebuilt
        // it 16 m lower.
        "berlin-cathedral" => {
            let (dome, lantern) = match s.phase {
                Some("imperial") => (COPPER, Some(96.)),
                Some("ruin") => (DARK, None),
                _ => (COPPER, Some(84.)),
            };
            s.masonry(STONE, [0., 0., 69., 67.], 0., 34.);
            s.rotunda(dome, [0., 0., 37., 37.], 34., lantern.unwrap_or(84.));
            s.rotunda(COPPER, [27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [-27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [27., -25., 14., 14.], 33., 55.);
            s.rotunda(COPPER, [-27., -25., 14., 14.], 33., 55.);
            if let Some(y) = lantern {
                s.needle(
                    GOLD,
                    [0., 0., 3., 5.],
                    y,
                    y + if y > 90. { 18. } else { 14. },
                );
            }
        }
        "berlin-central-station" => {
            s.curtain(GLASS, [0., 0., 207., 64.], 0., 11.);
            s.barrel(GLASS, [0., 0., 68., 171.], 11., 32.);
            s.curtain(GLASS, [54., 0., 28., 141.], 0., 43.);
            s.curtain(GLASS, [-54., 0., 28., 141.], 0., 43.);
        }
        "berliner-funkturm" => {
            s.truss(TILE, [0., 0., 27., 27.], 0., 147.);
            s.block(METAL, [0., 0., 13., 12.], 51., 57.);
            s.block(TILE, [0., 0., 9., 9.], 121., 126.);
        }
        "haus-der-kulturen-der-welt" => {
            s.oval(PALE, [0., 0., 78., 52.], 0., 13.);
            s.sail(WHITE, [0., 0., 94., 61.], 9., 27.);
            s.sail(WHITE, [0., -22., 94., 53.], 8., 23.);
        }
        // Schinkel's Schauspielhaus burnt out in 1945 and stood a roofless shell behind its
        // portico until it was rebuilt as a concert hall (1979-1984).
        "konzerthaus" => {
            if s.phase == Some("ruin") {
                s.masonry(STONE, [0., 0., 74., 43.], 0., 24.);
            } else {
                s.pitched(SAND, [0., 0., 74., 43.], 31.);
            }
            s.portico(PALE, [0., 24., 31., 12.], 0., 32.);
            s.stairs([0., 42., 29., 24.], 0., 8.);
            if s.phase != Some("ruin") {
                s.statue(COPPER, [0., 0., 6., 6.], 31., 38.);
            }
        }
        "memorial-to-the-murdered-jews-of-europe" => {
            s.stelae();
        }
        "olympiastadion-berlin" => {
            s.field(STONE, [0., 0., 221., 276.], 0., 26.);
            s.ring(WHITE, Vec2::new(0., 0.), [84.5, 112.], 26., 33.);
            s.masonry(STONE, [17., 135., 8., 8.], 0., 39.);
            s.masonry(STONE, [-17., 135., 8., 8.], 0., 39.);
        }
        "pergamon-museum" => {
            s.masonry(SAND, [47., 0., 35., 111.], 0., 22.);
            s.masonry(SAND, [-47., 0., 35., 111.], 0., 22.);
            s.masonry(PALE, [0., -36., 117., 43.], 0., 28.);
            s.portico(PALE, [0., -10., 42., 12.], 0., 23.);
        }
        // Wallot's Reichstag (1894) under a square glass and steel dome; burnt out in 1945, its
        // dome a bare frame until it was blown up in 1954, the shell left standing; rebuilt without a dome (1961-1973);
        // Foster's glass cupola from 1999.
        "reichstag-building" => {
            let ruin = matches!(s.phase, Some("frame" | "shell"));
            let body = if ruin { STONE } else { PALE };
            // Foster's building is hollow up close: the chamber under the open cupola.
            let foster = s.phase.is_none() && s.near();
            if foster {
                super::super::reichstag::body(s, body);
                s.facade(
                    DARK,
                    [0., 0., 137., 96.],
                    0.,
                    super::super::reichstag::WALL_TOP_M,
                    false,
                );
            } else {
                s.masonry(body, [0., 0., 137., 96.], 0., 28.);
            }
            for (x, z) in [(57.4, 37.4), (-57.4, 37.4), (57.4, -37.4), (-57.4, -37.4)] {
                s.masonry(STONE, [x, z, 23., 22.], 0., 36.);
            }
            match s.phase {
                Some("imperial") => {
                    s.masonry(STONE, [0., 0., 38., 38.], 28., 40.);
                    s.taper(GLASS, [0., 0., 36., 36.], 40., 68., [8., 8.]);
                    s.needle(GOLD, [0., 0., 3., 5.], 68., 74.);
                }
                Some("frame") => s.truss(METAL, [0., 0., 36., 36.], 28., 68.),
                Some("shell" | "postwar") => {}
                _ if foster => super::super::reichstag::dome(s),
                _ => s.vault(GLASS, [0., 0., 40., 40.], 28., 47.),
            }
            s.portico(body, [0., 51., 47., 12.], 0., 33.);
        }
        "schloss-charlottenburg" => {
            s.pitched(SAND, [0., 0., 172., 30.], 22.);
            s.pitched(SAND, [77., 35., 21., 87.], 19.);
            s.pitched(SAND, [-77., 35., 21., 87.], 19.);
            s.rotunda(COPPER, [0., 0., 17., 17.], 21., 44.);
            s.needle(GOLD, [0., 0., 3., 6.], 43., 50.);
        }
        "victory-column" => {
            s.oval(STONE, [0., 0., 28., 28.], 0., 8.);
            s.column(SAND, [0., 0., 15., 15.], 8., 60.);
            s.statue(GOLD, [0., 0., 5., 5.], 59., 67.);
        }
        _ => return None,
    }
    Some(())
}
