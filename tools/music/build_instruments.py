"""Cuts the scores' instruments from two public-domain (CC0) sample libraries by Versilian Studios:
VSCO 2 Community Edition and the Versilian Community Sample Library. The beasts that play before
there are people, and the electric instruments of the last hundred years, are made up here
(`beasts.py`, `machines.py`).

    git clone https://github.com/sgossner/VSCO-2-CE vsco
    git clone https://github.com/sgossner/VCSL vcsl
    uv run --with numpy --with scipy --with soundfile python tools/music/build_instruments.py \
        vsco vcsl crates/timefly/assets/sounds/score \
        crates/timefly_score/data/instruments.json data/sounds/manifest.json

For each recording chosen in `INSTRUMENTS` it writes one mono Vorbis file and its row in
instruments.json (its true pitch, the loop, its gain), and rewrites the score's entries in the
sounds' ledger. What it does to a recording:

- finds where the sound starts (for bowed sections, where it has nearly reached full voice) and
  drops what comes before;
- takes out the recording's steady background noise, learnt from its own quietest moment;
- held instruments: evens out the held part, and folds a cross-fade into the end of the loop at the
  spot where the wave best matches its start, so the loop has no seam;
- struck and plucked ones: keeps the ring until it is lost in the noise, or `keep` seconds;
- measures the pitch (the recordings are up to 15 cents off) and evens the loudness between notes.
"""
import concurrent.futures
import json
import os
import subprocess
import sys

import numpy as np
import soundfile as sf
from scipy import signal

import beasts
import machines

SR = 44100
SOURCES = {"vsco": "https://github.com/sgossner/VSCO-2-CE/blob/master/",
           "vcsl": "https://github.com/sgossner/VCSL/blob/master/",
           "beasts": "https://github.com/adsouza/time-fly/blob/main/tools/music/beasts.py",
           "machines": "https://github.com/adsouza/time-fly/blob/main/tools/music/machines.py"}
# The libraries made here: their voices, and what the ledger calls one.
MADE = {"beasts": (beasts.VOICES, "An imagined animal's"),
        "machines": (machines.VOICES, "An electric or electronic")}
STR = "Strings/"
CELLO = "Cello Section/spic/spic_"
VIOLA = "Viola Section/spic/Violas_spic_"
PIANO = "Chordophones/Zithers/Grand Piano, Steinway B/Sus/JHPiano_Sus_Close_%s_vl2_rr1.wav"
HARP = "Chordophones/Composite Chordophones/Concert Harp/KSHarp_%s1.wav"
VIBES = "Idiophones/Struck Idiophones/Vibraphone/Soft Mallets/Vibes_soft_%s_v2_rr1_Main.wav"
FLUTES = "Aerophones/Edge-blown Aerophones/"
STRUCK = "Idiophones/Struck Idiophones/"
DRUMS = "Membranophones/Struck Membranophones/"
MBIRA = ("Idiophones/Plucked Idiophones/Mbira dzaVadzimu Nyamaropa, Zimbabwe, Low B/"
         "MBira4_pluck_Main_%s.wav")
STRUMSTICK = "Chordophones/Composite Chordophones/Strumstick/Finger/Strumstick_Finger_Str%s.wav"
PSALTERY = "Chordophones/Zithers/Psaltery, Bowed and Plucked/Pluck/BowedPsaltery_%s.wav"
VCSL, VSCO, MACHINE = "vcsl:", "vsco:", "machines:"  # before a label, the library it is from
SNARES = DRUMS + "Snare Drum, "

# name: (library, path pattern, held?, seconds kept, [(name in the path, MIDI key)...]). The
# libraries name octaves differently, so each note's key is written out.
INSTRUMENTS = {
    "piano": ("vcsl", PIANO, False, 6.0, [
        ("F#1", 30), ("A#1", 34), ("D2", 38), ("F#2", 42), ("A#2", 46), ("D3", 50), ("F#3", 54),
        ("A#3", 58), ("E4", 64), ("G#4", 68), ("C5", 72), ("E5", 76), ("G#5", 80), ("C6", 84),
        ("F#6", 90)]),
    "harp": ("vcsl", HARP, False, 4.5, [
        ("D2_mf", 38), ("F2_mf", 41), ("A2_mf", 45), ("E3_mf", 52), ("G3_mf", 55), ("B3_mf", 59),
        ("D4_mf", 62), ("F4_mf", 65), ("A4_mf", 69), ("C5_mf", 72), ("E5_mf", 76)]),
    "vibraphone": ("vcsl", VIBES, False, 6.0, [
        ("E3", 64), ("G3", 67), ("B3", 71), ("D4", 74), ("F4", 77), ("A4", 81)]),
    "violins": ("vsco", STR + "Violin Section/susVib/VlnEns_susVib_%s_v2.wav", True, 5.5, [
        ("G2", 55), ("B2", 59), ("D3", 62), ("F#3", 66), ("A3", 69), ("C4", 72), ("E4", 76),
        ("G4", 79), ("B4", 83), ("D5", 86)]),
    "violas": ("vsco", STR + "Viola Section/susvib/ViolaEns_susvib_%s_v2_1.wav", True, 5.5, [
        ("G2", 55), ("B2", 59), ("D3", 62), ("F3", 65), ("A3", 69)]),
    "cellos": ("vsco", STR + "Cello Section/susvib/susvib_%s_v3_1.wav", True, 5.5, [
        ("E1", 40), ("G1", 43), ("B1", 47), ("D2", 50), ("F2", 53), ("A2", 57)]),
    "bass": ("vsco", STR + "Solo Contrabass/SusVib/BKCtbss_SusVib_%s_v3_rr1.wav", True, 5.5, [
        ("F#0", 30), ("A#0", 34), ("D1", 38), ("F#1", 42), ("A1", 45)]),
    # Violas right up: their bows bite sooner than the violins'.
    "short_strings": ("vsco", STR + "%s.wav", False, 0.9, [
        (CELLO + "C1_v2_RR1", 36), (CELLO + "E1_v2_RR1", 40), (CELLO + "G1_v2_RR1", 43),
        (CELLO + "B1_v2_RR1", 47), (CELLO + "D2_v2_RR1", 50), (VIOLA + "G2_v2_rr1", 55),
        (VIOLA + "B2_v2_rr1", 59), (VIOLA + "D3_v2_rr1", 62), (VIOLA + "F3_v2_rr1", 65),
        (VIOLA + "A3_v2_rr1", 69), (VIOLA + "C4_v2_rr1", 72), (VIOLA + "E4_v2_rr1", 76),
        (VIOLA + "G4_v2_rr1", 79)]),
    "tremolo": ("vsco", STR + "Violin Section/Trem/VlnEns_Trem_%s_v2.wav", True, 3.8, [
        ("G2", 55), ("D3", 62), ("A3", 69), ("E4", 76), ("B4", 83)]),
    "flute": ("vsco", "Woodwinds/Flute/susvib/LDFlute_susvib_%s_v1_1.wav", True, 4.5, [
        ("C4", 72), ("E4", 76), ("A4", 81), ("C5", 84)]),
    "clarinet": ("vsco", "Woodwinds/Clarinet/susLong/DCClar_susLong_%s_v2_rr1_sum.wav", True, 4.5, [
        ("F3", 65), ("A#3", 70), ("D4", 74), ("F4", 77)]),
    "horn": ("vsco", "Brass/F Horn/sus/MOHorn_sus_%s_1.wav", True, 4.5, [
        ("A2_v3", 57), ("C3_v3", 60), ("D4_v1", 74)]),
    "timpani": ("vsco", "Percussion/Timpani/Timpani%s_Hit_v3_rr1_Sum.wav", False, 2.0, [
        ("1", 41), ("2", 47), ("3", 49), ("4", 52), ("5", 54)]),
    "cymbal": ("vsco", "VSCO 1 Percussion/varMetal/Cymbals/susp/susp_hit_softmall_%s.wav", False,
               9.0, [("roll2_cresc", 60)]),
    # --- the parts of the world's own (compose_clouds.py) ---
    "recorder": ("vcsl", FLUTES + "Baroque Tenor Recorder/SusVib/TenRecorder_SusVib_%s_rr1_Main.wav",
                 True, 3.6, [("C3", 60), ("E3", 64), ("G3", 67), ("B3", 71), ("D4", 74),
                             ("F#4", 78), ("A4", 81)]),
    "bass_recorder": ("vcsl", FLUTES + "Baroque Bass Recorder/SusVib/BassRecorder_SusVib_%s_rr1_Main.wav",
                      True, 3.4, [("F2", 53), ("A2", 57), ("C3", 60), ("E3", 64), ("G3", 67),
                                  ("B3", 71)]),
    "ocarina": ("vcsl", FLUTES + "Ocarina, Typical/Sustains/SusVib/StdOcarina_SusVib_%s.wav", True,
                3.8, [("A3", 69), ("C4", 72), ("D#4", 75), ("F#4", 78), ("A4", 81), ("C5", 84)]),
    "harmonica": ("vcsl", "Aerophones/Free Aerophones/Harmonica-Hohner-Special20-C/Sustains/Vib/"
                  "Hohner-Special20_Vib_%s.wav", True, 4.0, [
                      ("C3", 60), ("E3", 64), ("G3", 67), ("C4", 72), ("E4", 76), ("G4", 79)]),
    "didgeridoo": ("vcsl", "Aerophones/Lip Aerophones/Didgeridoo/%s", True, 6.0, [
        ("Didgeridoo1_Sus2_Main.wav", 37)]),
    "fiddle": ("vsco", STR + "Solo Violin/Arco Vib/LLVln_ArcoVib_%s_f.wav", True, 4.5, [
        ("G3", 55), ("C4", 60), ("E4", 64), ("G4", 67), ("C5", 72), ("E5", 76), ("G5", 79),
        ("C6", 84)]),
    "strumstick": ("vcsl", STRUMSTICK, False, 2.6, [
        ("1_Main_D2_vl2_rr1", 50), ("2_Main_A2_vl2_rr1", 57), ("2_Main_C#3_vl2_rr1", 61),
        ("3_Main_E3_vl2_rr1", 64), ("3_Main_G3_vl2_rr1", 67), ("3_Main_A3_vl2_rr1", 69),
        ("3_Main_C#4_vl2_rr1", 73), ("3_Main_E4_vl2_rr1", 76), ("3_Main_G4_vl2_rr2", 79)]),
    "zither": ("vcsl", "Chordophones/Zithers/Dan Tranh/Normal/%s_f_1.wav", False, 3.2, [
        ("B1", 47), ("D#2", 51), ("F#2", 54), ("B2", 59), ("D#3", 63), ("F#3", 66), ("B3", 71),
        ("D#4", 75), ("F#4", 78), ("B4", 83)]),
    "psaltery": ("vcsl", PSALTERY, False, 2.6, [
        ("A#3_Main_Pluck_rr1", 70), ("D4_Main_Pluck_rr1", 74), ("F#4_Main_Pluck_rr1", 78),
        ("A#4_Main_Pluck_rr1", 82), ("D5_Main_Pluck_rr1", 86)]),
    "balafon": ("vcsl", STRUCK + "Balafon/Traditional Mallet/EthnicXylo_tradM_%s_vl3_rr1_Mid.wav",
                False, 1.2, [("C#3", 61), ("F3", 65), ("C4", 72), ("F4", 77), ("C5", 84)]),
    "mbira": ("vcsl", MBIRA, False, 2.6, [
        ("B2_13_50_100_rr3", 59), ("E3_9_50_100_rr4", 64), ("F#3_11_50_100_rr2", 66),
        ("G#3_7_50_100_rr2", 68), ("B3_3_50_100_rr2", 71), ("C#4_17_50_100_rr1", 73),
        ("E4_19_50_100_rr2", 76), ("F#4_20_50_100_rr3", 78)]),
    "marimba": ("vcsl", STRUCK + "Marimba/Marimba_hit_Outrigger_%s_med_01.wav", False, 1.6, [
        ("C2", 48), ("G2", 55), ("F3", 65), ("C4", 72), ("G4", 79), ("B4", 83)]),
    "metallophone": ("vcsl", STRUCK + "Vibraphone/Hard Mallets/Vibes_hard_%s_v3_rr1_Main.wav",
                     False, 3.0, [("A2", 57), ("C3", 60), ("E3", 64), ("G3", 67), ("B3", 71),
                                  ("D4", 74), ("F4", 77), ("A4", 81), ("C5", 84)]),
    "bowed_metal": ("vcsl", STRUCK + "Vibraphone/Bowed/Vibes_bowed_%s_rr1_Main.wav", True, 5.0, [
        ("A2", 57), ("E3", 64), ("G3", 67), ("D4", 74), ("A4", 81)]),
    "glasses": ("vcsl", "Idiophones/Friction Idiophones/Wine Glasses/Sustains/%s_Main.wav", True, 5.0, [
        ("Slow/glass1_D#4_Slow_1", 75), ("Fast/glass2_F#4_Fast_1", 78),
        ("Fast/glass3_A#4_Fast_1", 82), ("Fast/glass4_D5_Fast_1", 86)]),
    "plucked_bass": ("vsco", STR + "Solo Contrabass/Pizz/BKCtbss_Pizz_%s_rr1.wav", False, 1.8, [
        ("E0_v3", 28), ("A#0_v3", 34), ("E1_v3", 40), ("A1_v1", 45), ("E2_v1", 52)]),
    # Each key is its own drum: compose_clouds.py names them.
    "percussion": (None, "%s", False, 1.6, [
        (VSCO + "VSCO 1 Percussion/drums/other/ethnic/giant/mallet/EthnicLargeMallet_hit_f_1.wav", 35),
        (VCSL + DRUMS + "Frame Drum/HDrumL_Hit_v3_rr1_Sum.wav", 36),
        (VCSL + DRUMS + "Frame Drum/HDrumL_HitMuted_v3_rr1_Sum.wav", 37),
        (VCSL + DRUMS + "Frame Drum/HDrumS_Hit_v3_rr1_Sum.wav", 38),
        (VCSL + DRUMS + "Frame Drum/HDrumS_HitMuted_v3_rr1_Sum.wav", 39),
        (VCSL + STRUCK + "Slit Drum/LogDrumLo_MedM_v3_rr1_Sum.wav", 40),
        (VCSL + STRUCK + "Slit Drum/LogDrumHi_MedM_v3_rr1_Sum.wav", 41),
        (VSCO + "VSCO 1 Percussion/varWood/log_drum/slitdrum0_ff_1.wav", 42),
        (VSCO + "VSCO 1 Percussion/varWood/log_drum/slitdrum1_ff_1.wav", 43),
        (VSCO + "VSCO 1 Percussion/varWood/log_drum/slitdrum2_ff_1.wav", 44),
        (VSCO + "VSCO 1 Percussion/varWood/log_drum/slitdrum3_ff_1.wav", 45),
        (VCSL + DRUMS + "Darbuka/Darbuka_1_hit_vl2_rr1.wav", 46),
        (VCSL + DRUMS + "Darbuka/Darbuka_2_hit_vl2_rr1.wav", 47),
        (VCSL + DRUMS + "Darbuka/Darbuka_3_hit_vl2_rr1.wav", 48),
        (VCSL + DRUMS + "Darbuka/Darbuka_4_hit_vl2_rr1.wav", 49),
        (VCSL + DRUMS + "Darbuka/Darbuka_5_hit_vl2_rr1.wav", 50),
        (VCSL + STRUCK + "Tambourine 1/Tamb1_Hit_v2_rr1_Mid.wav", 51),
        (VCSL + STRUCK + "Tambourine 1/Tamb1_Shake_rr1_Mid.wav", 52),
        (VCSL + STRUCK + "Claves/Claves1_Hit_v3_rr1_Mid.wav", 53),
        (VCSL + STRUCK + "Woodblock/wood_click_f_rr1.wav", 54),
        (VCSL + STRUCK + "Shaker, Large/LShaker_Shake1D_rr2_Mid.wav", 55),
        (VCSL + STRUCK + "Shaker, Large/LShaker_Shake1U_rr1_Mid.wav", 56),
        (VCSL + STRUCK + "Shaker, Small/Mid_ShakerHighFaster_Down_rr1.wav", 57),
        (VCSL + STRUCK + "Shaker, Small/Mid_ShakerHighFaster_Up_rr1.wav", 58),
        (VCSL + DRUMS + "Conga/Conga_HitN_v3_rr1_Sum.wav", 59),
        (VCSL + DRUMS + "Conga/Quinto_HitN_v3_rr1_Sum.wav", 60),
        (VCSL + DRUMS + "Conga/Tumba_HitN_v4_rr1_Sum.wav", 61),
        (VCSL + DRUMS + "Bongos/BongoH_Hit1_v3_rr1_Mid.wav", 62),
        (VCSL + DRUMS + "Bongos/BongoL_Hit1_v3_rr1_Mid.wav", 63),
        (VCSL + STRUCK + "Agogo Bells/Agogo_Low_v2_rr1_Mid.wav", 64),
        (VCSL + STRUCK + "Agogo Bells/Agogo_High_v2_rr1_Mid.wav", 65)]),
    # An octave apart, so each can be tuned a few keys up or down.
    "gongs": ("vcsl", "%s.wav", False, 8.0, [
        (STRUCK + "Gong 1/gong_mf", 36), (STRUCK + "Gong 1/gong_2_mp", 48),
        (STRUCK + "Hand Bells, Nepalese/HB_1", 60), (STRUCK + "Finger Cymbals/Fing_Cymb", 72),
        ("Membranophones/Other Membranophones/Ocean Drum/OceanDrum_Sus_1_Mid", 84)]),
    # What lived before people (beasts.py).
    "beast_horn": ("beasts", "horn %s", True, 4.2, [("", k) for k in (41, 46, 51, 56, 61)]),
    "beast_roar": ("beasts", "roar %s", False, 3.4, [("", k) for k in (31, 38, 45, 52)]),
    "beast_boom": ("beasts", "boom %s", False, 2.4, [("", k) for k in (26, 33, 40)]),
    "beast_chirp": ("beasts", "chirp %s", False, 0.5, [("", k) for k in (69, 76, 83)]),
    # --- the ages' own (compose_ages.py) ---
    "harpsichord": ("vcsl", "Chordophones/Zithers/Harpsichord, French/Sustains/"
                    "Harpsi2_Normal_%s_rr1_Main.wav", False, 2.6, [
                        ("D1", 38), ("A#1", 46), ("E2", 52), ("A#2", 58), ("E3", 64), ("A#3", 70),
                        ("E4", 76), ("A#4", 82)]),
    "upright_piano": ("vcsl", "Chordophones/Zithers/Upright Piano, Knight/Sustains/"
                      "Player_vl2_rr1_%s.wav", False, 2.6, [
                          ("F0", 29), ("C#1", 37), ("G1", 43), ("C#2", 49), ("G2", 55), ("C#3", 61),
                          ("G3", 67), ("C#4", 73), ("G4", 79), ("C#5", 85), ("A5", 93)]),
    "oboe": ("vsco", "Woodwinds/Oboe/Vib/Oboe_Vib_%s_v3_Main.wav", True, 3.4, [
        ("A#2", 58), ("D3", 62), ("F3", 65), ("A#3", 70), ("D4", 74), ("F4", 77), ("A#4", 82)]),
    "trumpet": ("vsco", "Brass/Trumpet/susvib/Sum_SHTrumpet_susvib_%s_v2_rr1.wav", True, 3.2, [
        ("A2", 57), ("C3", 60), ("D#3", 63), ("G3", 67), ("A#3", 70), ("D4", 74), ("F4", 77),
        ("A4", 81), ("C5", 84)]),
    "muted_trumpet": ("vsco", "Brass/Trumpet/harmonM-sus/Sum_SHTrumpet_harmonM-sus_%s_v3_rr1.wav",
                      True, 3.2, [("C3", 60), ("D#3", 63), ("G#3", 68), ("A#3", 70), ("D4", 74),
                                  ("F4", 77), ("A4", 81)]),
    "trombone": ("vsco", "Brass/Tenor Trombone/vib/tenortbn_vib_%s_v1_1.wav", True, 3.2, [
        ("F1", 41), ("A#1", 46), ("D#2", 51), ("G#2", 56), ("C3", 60), ("D#3", 63)]),
    "tuba": ("vsco", "Brass/Tuba/stac/Tuba3_stac_%s_v2_rr1_Sum.wav", False, 0.9, [
        ("A#0", 34), ("D#1", 39), ("A#1", 46), ("D2", 50)]),
    "saxophone": ("vcsl", "Aerophones/Reed Aerophones/Tenor Saxophone/Vibrato/"
                  "BrettTenor_Vib_Main_%s.wav", True, 3.2, [
                      ("C2_var4", 48), ("E2_var2", 52), ("A#2_var4", 58), ("D3_var1", 62),
                      ("F#3_var2", 66), ("A#3_var3", 70), ("E4_var4", 76), ("G#4_var3", 80)]),
    "fm_piano": ("vcsl", "Electrophones/TX81Z/FM Piano/FMPiano_%s_vl2.wav", False, 3.0, [
        ("G#2", 44), ("E3", 52), ("C4", 60), ("G#4", 68), ("E5", 76), ("C6", 84)]),
    "clavinet": ("vcsl", "Electrophones/TX81Z/Clavisynth/Clavisynth_%s_vl2.wav", False, 1.4, [
        ("G#0", 44), ("E1", 52), ("C2", 60), ("G#2", 68), ("E3", 76)]),
    "electric_bass": ("machines", "bass %s", False, 2.0, [("", k) for k in (28, 33, 38, 43, 50)]),
    "electric_guitar": ("machines", "guitar %s", False, 2.4, [
        ("", k) for k in (43, 48, 53, 58, 63, 68, 73, 79)]),
    "electric_organ": ("machines", "organ %s", True, 3.4, [("", k) for k in (48, 54, 60, 66, 72, 78)]),
    "synth_pad": ("machines", "pad %s", True, 4.6, [("", k) for k in (48, 54, 60, 66, 72, 78)]),
    "synth_lead": ("machines", "lead %s", True, 3.4, [("", k) for k in (55, 61, 67, 73, 79, 85)]),
    "synth_bass": ("machines", "synth_bass %s", False, 1.2, [("", k) for k in (28, 33, 38, 44)]),
    "synth_pluck": ("machines", "synth_pluck %s", False, 1.0, [
        ("", k) for k in (52, 58, 64, 70, 76, 82)]),
    "log_drum": ("machines", "log_drum %s", False, 1.2, [("", k) for k in (29, 34, 39, 44)]),
    # Each key is its own drum: compose_ages.py names them.
    "drum_kit": (None, "%s", False, 1.8, [
        (VCSL + DRUMS + "Bass Drum 1/BDrumNew_hit_v5_rr1_Sum.wav", 35),
        (MACHINE + "kit_kick", 36),
        (VCSL + SNARES + "Modern 2/Snare3M_Xstick_v2_rr1_Mid.wav", 37),
        (VCSL + SNARES + "Modern 1/Snare2_HitSN_v7_rr1_Mid.wav", 38),
        (VCSL + SNARES + "Rope Tension/Low/RopeSnare_low_sn_Main_vl3_rr1.wav", 39),
        (VCSL + STRUCK + "Claps/Clap_rr1.wav", 40),
        (VCSL + STRUCK + "Hi-Hat Cymbal/HiHat_HitC_v3_rr1_Mid.wav", 42),
        (VCSL + STRUCK + "Hi-Hat Cymbal/HiHat_Close_rr1_Mid.wav", 44),
        (VCSL + DRUMS + "Tom 2/Stick/TomL_HitS_v3_rr1_Mid.wav", 45),
        (VCSL + STRUCK + "Hi-Hat Cymbal/HiHat_HitO_rr1_Mid.wav", 46),
        (VCSL + DRUMS + "Tom 1/Stick/TomH_HitS_v3_rr1_Mid.wav", 48),
        (VCSL + STRUCK + "Clash Cymbals 1/cymbal_crash1_mf1.wav", 49),
        (VCSL + STRUCK + "Suspended Cymbal 2/susCymb2_hit_stick_mf1.wav", 51),
        (VCSL + STRUCK + "Cowbells/Cowbell2_Muted_v3_rr1_Mid.wav", 56),
        (MACHINE + "deep_kick", 60), (MACHINE + "house_kick", 61), (MACHINE + "machine_snare", 62),
        (MACHINE + "gated_snare", 63), (MACHINE + "machine_clap", 64), (MACHINE + "closed_hat", 65),
        (MACHINE + "open_hat", 66), (MACHINE + "machine_rim", 67),
        (VCSL + STRUCK + "Triangles/Triangle1_Hit_v2_rr1_Mid.wav", 81)]),
}
UNPITCHED = {"cymbal", "percussion", "gongs", "beast_horn", "beast_roar", "beast_boom",
             "beast_chirp", "drum_kit", "log_drum"}
# Struck things as different as a gong and a clave are matched by their first moment, not their ring.
BY_STROKE = {"percussion", "gongs", "beast_chirp", "drum_kit"}
ROLLS = {"cymbal"}  # it grows, so its loudness is that of its height
# Instruments with little above 10 kHz are kept at half the sample rate, for half the memory.
HALF_RATE = {"violas", "cellos", "bass", "clarinet", "horn", "timpani", "bass_recorder",
             "didgeridoo", "plucked_bass", "beast_horn", "beast_roar", "beast_boom", "trombone",
             "tuba", "electric_bass", "synth_bass", "log_drum"}


def rms_curve(x, window):
    """The loudness round each sample over `window` seconds."""
    n = int(window * SR)
    return np.sqrt(np.maximum(signal.fftconvolve(x * x, np.ones(n) / n, "same"), 1e-16))


def mono(x):
    """Both microphones mixed, or the louder one alone where they would cancel."""
    left, right = x[:, 0], x[:, -1]
    if np.corrcoef(left, right)[0, 1] > 0.3:
        return 0.5 * (left + right)
    return left if (left ** 2).sum() > (right ** 2).sum() else right


def quieten_noise(x):
    """Takes the steady noise, as heard in the recording's quietest quarter second, out of it."""
    f, t, z = signal.stft(x, SR, nperseg=2048, noverlap=1536)
    power = np.abs(z) ** 2
    frames = max(4, int(0.25 * SR / 512))
    level = np.convolve(power.sum(0), np.ones(frames) / frames, "valid")
    start = int(np.argmin(level + 1e-20))
    noise = power[:, start:start + frames].mean(1, keepdims=True)
    gain = np.sqrt(np.clip(1 - 2.5 * noise / np.maximum(power, 1e-20), 0.1 ** 2, 1))
    gain = signal.convolve2d(gain, np.ones((3, 5)) / 15, "same", "symm")
    return signal.istft(z * gain, SR, nperseg=2048, noverlap=1536)[1][:len(x)]


def cents_off(x, key):
    """How far (cents) the pitch of `x` is from `key`: where the sound best repeats itself after
    about one, two... eight periods of that key."""
    f0 = 440 * 2 ** ((key - 69) / 12)
    x = x[:2 * SR] * np.hanning(min(len(x), 2 * SR))
    spectrum = np.abs(np.fft.rfft(x, 2 * len(x))) ** 2
    fine = 8  # samples of the correlation per sample of the sound
    repeat = np.fft.irfft(spectrum, 2 * len(x) * fine)
    total = weight = 0.0
    for periods in range(1, 9):
        lag = periods * SR / f0 * fine
        lo, hi = (int(lag * 2 ** (c / 1200)) for c in (-45, 46))
        peak = lo + int(np.argmax(repeat[lo:hi]))
        w = periods * max(repeat[peak], 0) + 1e-20
        total += w * 1200 * np.log2(lag / peak)
        weight += w
    return total / weight


def loop(x, seconds):
    """`x` cut to `seconds` with a seamless loop, and the loop's first and last sample. The end
    is chosen where the wave (its vibrato and all) best matches the start."""
    fade, first = int(0.35 * SR), int(1.3 * SR) // 2 * 2
    # Even out the held part's slow drift in loudness, so the loop doesn't pulse.
    level = rms_curve(x, 0.6)
    held = np.median(level[first:int(seconds * SR)])
    even = np.clip(held / level, 0.4, 2.5)
    ramp = np.clip((np.arange(len(x)) - 0.4 * SR) / (0.6 * SR), 0, 1)
    x = x * (1 + ramp * (even - 1))
    head = x[first - fade:first]
    lo, hi = int((seconds - 1.6) * SR), int(seconds * SR)
    span = x[lo - fade:hi]
    match = signal.fftconvolve(span, head[::-1], "valid")
    energy = np.sqrt(np.maximum(signal.fftconvolve(span ** 2, np.ones(fade), "valid"), 1e-12))
    best = int(np.argmax(match / energy))
    likeness = match[best] / energy[best] / np.sqrt((head ** 2).sum())
    end = (lo + best) // 2 * 2
    t = np.arange(fade) / fade
    # Alike waves add in step (a straight fade); unlike ones add as noise does (equal power).
    power = 1 - 0.5 * np.clip(likeness, 0, 1)
    out = x[:end + 64].copy()
    out[end - fade:end] = x[end - fade:end] * (1 - t) ** power + head * t ** power
    out[end:] = out[first:first + 64]
    return out, first, end, likeness


def cut(library, path, held, seconds, key, name):
    if library in MADE:
        voices, _ = MADE[library]
        x = voices[path.split()[0]](key, SR)
    else:
        x, rate = sf.read(os.path.join(library, path), always_2d=True)
        x = mono(x)
        if rate != SR:
            x = signal.resample_poly(x, SR, rate)
        x = signal.sosfiltfilt(signal.butter(2, 25, "high", fs=SR, output="sos"), x)
        x = quieten_noise(x)
    level = rms_curve(x, 0.01)
    if held:
        # Bowed sections take up to half a second to speak; start them close to full voice, so a
        # tune stays on the beat. The game's own attack softens the start.
        voice = 0.6 if path.startswith(STR) else 0.2
        level = rms_curve(x, 0.03)
        begin = int(np.argmax(level > voice * np.median(level[SR:4 * SR])))
    else:
        begin = int(np.argmax(level > level.max() * 0.02))
    x = x[max(0, begin - int(0.004 * SR)):]
    row, how = {}, ""
    if held:
        assert len(x) > (seconds + 0.3) * SR, f"{path}: only {len(x) / SR:.1f} s"
        x, first, end, likeness = loop(x, seconds)
        row["loop"] = [first, end]
        how = f"held part evened and looped ({first / SR:.2f}-{end / SR:.2f} s)"
        steady = x[first:end]
        print(f"{name} {key}: loop {(end - first) / SR:.2f} s, likeness {likeness:.2f}")
    else:
        level = rms_curve(x, 0.1)
        ring = np.nonzero(level > level.max() * 0.004)[0][-1]
        x = x[:min(ring, int(seconds * SR))]
        fade = min(len(x) // 3, int(1.5 * SR))
        x[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade)) ** 2
        steady = x[int(0.08 * SR):]
        how = f"cut to {len(x) / SR:.1f} s with a fade"
    x[:88] *= np.linspace(0, 1, 88)
    if name in UNPITCHED:
        off = 0.0
    elif name == "timpani":
        # A drum's overtones aren't multiples of its note: take its strongest tone near the key.
        spectrum = np.abs(np.fft.rfft(x * np.hanning(len(x)), 8 * len(x)))
        low, high = (int(440 * 2 ** ((key + d - 69) / 12) * 8 * len(x) / SR) for d in (-0.6, 1.2))
        tone = low + np.argmax(spectrum[low:high])
        off = 100 * (69 + 12 * np.log2(tone * SR / (8 * len(x)) / 440) - key)
    else:
        off = cents_off(steady, key)
    row["key"] = round(key + off / 100, 3)
    # Loudness: the held part, or the first half second of a struck note.
    loudest = int(np.argmax(rms_curve(x, 0.3))) if name in ROLLS else int(0.25 * SR)
    loud = steady if held else x[max(0, loudest - int(0.25 * SR)):loudest + int(0.25 * SR)]
    if name in ROLLS:
        print(f"{name} {key}: loudest at {loudest / SR:.2f} s")
    loudness = np.sqrt((loud ** 2).mean())
    peak = np.abs(x).max()
    # The file is as loud as fits; the row's gain brings every note to the same loudness.
    scale = 0.7 / peak
    if name in BY_STROKE:
        stroke = rms_curve(x, 0.08).max() * scale
        row["gain"] = round(float(np.clip(0.3 / stroke, 0.7, 3.0)), 4)
    else:
        row["gain"] = round(float(0.1 / (loudness * scale)), 4)
    return x * scale, row, off, how


def make(job):
    """Cuts one recording and writes its file. Gives its table row, its entry in the ledger, and
    its size (bytes), samples and length (s)."""
    name, library, path, held, seconds, key, source, assets = job
    x, row, off, how = cut(library, path, held, seconds, key, name)
    file, rate = f"{name}_{key}.ogg", SR
    out = os.path.join(assets, file)
    if name in HALF_RATE:
        x, rate = signal.resample_poly(x, 1, 2), SR // 2
        row["loop"] = [n // 2 for n in row["loop"]] if held else None
        row = {k: v for k, v in row.items() if v is not None}
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(rate), "-ac",
                    "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "1", "-fflags", "+bitexact",
                    "-flags:a", "+bitexact", out],
                   input=x.astype(np.float32).tobytes(), check=True)
    print(f"{name} {key}  {len(x) / rate:.2f} s, {off:+.0f} cents, gain {row['gain']}")
    entry = {"file": f"score/{file}", "title": os.path.basename(path),
             "author": "Versilian Studios"}
    if source in MADE:
        entry["title"] = (f"{MADE[source][1]} {path.strip().replace('_', ' ')} at key {key} "
                          "(made for Time Fly)")
        entry["author"] = "Time Fly"
        entry["source"] = SOURCES[source]
        cleaned = "synthesised"
    else:
        entry["source"] = (SOURCES[source] + path).replace(" ", "%20").replace("#", "%23")
        cleaned = "noise reduced"
    entry["licence"] = "CC0-1.0"
    entry["edits"] = f"tools/music/build_instruments.py: mono {rate / 1000:g} kHz, {cleaned}, {how}"
    return {"file": file, **row}, entry, os.path.getsize(out), len(x), len(x) / rate


def main():
    vsco, vcsl, assets, table_path, ledger_path = sys.argv[1:]
    folders = {"vsco": vsco, "vcsl": vcsl, **{library: library for library in MADE}}
    os.makedirs(assets, exist_ok=True)
    jobs = []
    for name, (library, pattern, held, seconds, zones) in INSTRUMENTS.items():
        for label, key in zones:
            source, path = library, pattern % label
            if source is None:
                source, path = path.split(":", 1)
            jobs.append((name, folders[source], path, held, seconds, key, source, assets))
    with concurrent.futures.ProcessPoolExecutor() as pool:
        made = list(pool.map(make, jobs))
    table = {name: [] for name in INSTRUMENTS}
    for job, (row, *_) in zip(jobs, made):
        table[job[0]].append(row)
    entries = [entry for _, entry, *_ in made]
    size, samples, length = (sum(m[i] for m in made) for i in (2, 3, 4))
    with open(table_path, "w") as f:
        lines = [f'  "{n}": [\n' + ",\n".join("    " + json.dumps(r) for r in rows) + "\n  ]"
                 for n, rows in table.items()]
        f.write("{\n" + ",\n".join(lines) + "\n}\n")
    with open(ledger_path) as f:
        ledger = json.load(f)
    kept = [e for e in ledger["sounds"] if not e["file"].startswith("score/")]
    ledger["sounds"] = sorted(kept + entries, key=lambda e: e["file"])
    with open(ledger_path, "w") as f:
        json.dump(ledger, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print(f"{len(entries)} files, {length:.0f} s, {size / 1e6:.2f} MB, {2 * samples / 1e6:.1f} MB in memory")


if __name__ == "__main__":
    main()
