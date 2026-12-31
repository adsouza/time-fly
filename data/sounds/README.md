# Sounds

The ledger of every recorded sound the game plays (`manifest.json`). The files themselves are
Ogg Vorbis in `crates/timefly/assets/sounds/`, loaded when first played (on the web, fetched then),
never compiled into the program. Sounds made in code at run time
(`crates/timefly/src/audio/synth.rs`) have no files and no entries. A cue that no CC0 recording
fits may be synthesised offline by `tools/sounds/synth_cues.py`; its file is listed like any
other, with the script as its source.

## Licences (sound plan D2, owner 2026-12-13)

- **CC0 or public domain** by default.
- **CC BY** only where nothing CC0 fits; the author is credited in `assets/credits.txt`.
- **Never** non-commercial (NC), no-derivatives (ND) or share-alike (SA) licences, the BBC Sound
  Effects licence, or royalty-free packs whose terms forbid sharing the raw files (Sonniss GDC
  bundles): the repository is public, so every file in it is redistributed as is.

## An entry

```json
{
  "file": "animals/owl_hoot_1.ogg",
  "title": "Tawny owl hoot",
  "author": "someone",
  "source": "https://freesound.org/people/someone/sounds/123456/",
  "licence": "CC0-1.0",
  "edits": "Trimmed to 2.1 s, mixed to mono, loudness normalised, Vorbis q2 at 44.1 kHz."
}
```

`licence` is one of `CC0-1.0`, `public-domain`, `CC-BY-3.0` or `CC-BY-4.0`. The test
`audio::manifest::tests` checks that every file is listed, every entry's file exists, every
licence is allowed and every CC BY author is in the credits.

## Making a file

The animal calls were chosen from Freesound's CC0 search by title and spectrogram, cut to their
loudest call (the cut moved back to the quiet before it), high-passed at 60 Hz, levelled to an
RMS of -18 dBFS over the louder half with peaks under -1 dBFS, and encoded as below. Each entry's
`edits` gives the cut.

The whale's song (`animals/whale_*.ogg`) is NOAA Fisheries' own recording of a humpback, a US
federal work. Its page also has recordings lent by others (Cornell, the Alfred Wegener Institute,
Fisheries and Oceans Canada and more), which are not public domain: the PDF of citations linked
there says whose each is. It is high-passed at 40 Hz, not 60, to keep the deepest groans.

From the downloaded original (or Freesound's high-quality preview of a CC0 sound): trim, fade the
ends, mix to mono, normalise to about −16 LUFS (one-shots peak at −1 dBFS), and encode with
`ffmpeg -i in.wav -ac 1 -ar 44100 -c:a libvorbis -q:a 2 out.ogg`. Loops are cut at zero
crossings with a short cross-fade so they repeat without a click.

The game has no cars, so no recording may have motor traffic or car horns in it (owner
2026-12-21). A title, a spectrogram glance or a tag is not enough to tell: read the recordist's
description, run the cut through an audio event classifier (YAMNet's vehicle and horn classes),
and look for tones that hold one pitch for a few tenths of a second, which is how a horn too
faint for the classifier shows.

Modern towns play a recording from where their language is spoken (`audio::streets`, owner
2026-12-21), so read where it was made in the recordist's description: a "Shopping Street" by
someone who also recorded Japan was in Hawaii. No free, car-free recording was found on
2026-12-21 of Persian, Burmese, Hausa, or any Nilo-Saharan or Khoisan language in a town; those
places borrow a neighbour's.

Voices must carry the whole loop. The first Bangkok cut opened on seconds of market noise with no
voice (owner 2026-12-21), so check the classifier's speech score window by window, not only its
mean.

## The orchestra

`score/` holds the instruments of the game's music, single notes from Versilian Studios' two CC0
libraries (VSCO 2 Community Edition and VCSL). `tools/music/build_instruments.py` cuts them from
clones of those repositories, measures each note's tuning and loudness, finds where a held note
can go round, and writes the files, their entries in `manifest.json` and the table the game plays
from (`crates/timefly_score/data/instruments.json`), so change the script rather than the files.
The music itself is in `crates/timefly_score/data/`: `deep_time.mid`, over the globe, written by
`tools/music/compose.py`; `ages/*.mid`, a piece for each stretch of the last hundred thousand years,
also over the globe, by `tools/music/compose_ages.py`; and `clouds/*.mid`, one short piece for each
part of the world, by `tools/music/compose_clouds.py`. `loading.mid` is the web page's loading music, which
`tools/music/compose_loading.py` writes together with the recording the page plays,
`packaging/web/loading-music.mp3`. `vehicles/minibus_song_*.ogg`, the film songs of Karachi's minibuses,
are `tools/music/compose_minibus.py`'s: written for the game too, and recorded as a bus's speakers
would play them. `vehicles/siren_*.ogg`, the sirens of New York's ambulances, are not recordings
either: `tools/sounds/synth_siren.py` makes them, `tools/sounds/synth_ox_cart.py` the creak of the
ox carts, `vehicles/ox_cart.ogg`, and `tools/sounds/synth_tuk_tuk.py` the putter of the three-wheelers,
`vehicles/tuk_tuk.ogg`. YAMNet took each of the three recordings of a wind turbine tried for
vehicles, so `tools/sounds/synth_wind_turbine.py` makes `wind/wind_turbine.ogg`. The libraries have no sitar, koto, oud, erhu or gamelan, so
their nearest relatives play. The `beast_*` files are not recordings: `tools/music/beasts.py` makes
them. So does `tools/music/machines.py` the electric and electronic ones (guitar, bass, organ,
electric piano, clavinet, synthesisers, the log drum and the drum machine in `drum_kit_*`).
