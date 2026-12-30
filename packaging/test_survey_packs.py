"""Fetching pinned packs from Time Fly Data over a connection that comes and goes."""

import subprocess

import pytest

import survey_packs
from fetch_osm_history import digest


@pytest.fixture
def remote(tmp_path, monkeypatch):
    """A data repository with one pack that isn't there until it is moved to `REPO`."""
    built = tmp_path / "built"
    (built / "packs").mkdir(parents=True)
    (built / "packs/0.bin").write_bytes(b"pack")

    def git(*args):
        identity = ["-c", "user.name=Test", "-c", "user.email=test@example.com"]
        return subprocess.check_output(["git", *identity, *args], cwd=built, text=True).strip()

    git("init", "-q")
    git("add", ".")
    git("commit", "-q", "--no-gpg-sign", "-m", "One pack")
    monkeypatch.setattr(survey_packs, "REPO", str(tmp_path / "remote"))
    return built, tmp_path / "remote", git("rev-parse", "HEAD")


def waits(monkeypatch, then=lambda: None):
    """The waits asked for, each over at once, after `then`."""
    asked = []

    def sleep(seconds):
        asked.append(seconds)
        then()

    monkeypatch.setattr(survey_packs, "sleep", sleep)
    return asked


def targets(tmp_path):
    return {"packs": (tmp_path / "assets", {"0.bin": digest(b"pack")})}


def test_a_lost_connection_is_tried_again_after_a_few_seconds(tmp_path, monkeypatch, remote):
    built, there, commit = remote
    asked = waits(monkeypatch, then=lambda: built.rename(there))
    survey_packs.fetch(commit, ["packs"], targets(tmp_path))
    assert (tmp_path / "assets/0.bin").read_bytes() == b"pack"
    assert asked == [survey_packs.RETRY_DELAYS_S[0]]


def test_a_connection_that_stays_lost_fails_in_the_end(tmp_path, monkeypatch, remote):
    asked = waits(monkeypatch)
    with pytest.raises(subprocess.CalledProcessError):
        survey_packs.fetch(remote[2], None, targets(tmp_path))
    assert asked == list(survey_packs.RETRY_DELAYS_S)
    assert not (tmp_path / "assets").exists()


def test_a_pack_that_differs_from_its_pin_is_not_asked_for_again(tmp_path, monkeypatch, remote):
    built, there, commit = remote
    built.rename(there)
    asked = waits(monkeypatch)
    wrong = {"packs": (tmp_path / "assets", {"0.bin": digest(b"other")})}
    with pytest.raises(ValueError, match="differs from its pin"):
        survey_packs.fetch(commit, ["packs"], wrong)
    assert asked == []


def test_only_the_packs_that_differ_are_downloaded(tmp_path, monkeypatch, remote):
    built, there, commit = remote
    built.rename(there)
    here = tmp_path / "assets"
    here.mkdir()
    kept = {f"{i}.bin": digest(str(i).encode()) for i in range(1, 11)}
    for i in range(1, 11):
        (here / f"{i}.bin").write_bytes(str(i).encode())
    (here / "0.bin").write_bytes(b"an older pack")
    asked = []
    download = survey_packs._download
    monkeypatch.setattr(
        survey_packs, "_download", lambda *args: (asked.append(args[2:]), download(*args))
    )
    pins = {"0.bin": digest(b"pack"), **kept}
    # The data repository holds none of the ten others, so asking for them would fail.
    survey_packs.fetch(commit, ["packs"], {"packs": (here, pins)})
    survey_packs.check(here, pins)
    assert asked == [(None, {"packs": (here, {"0.bin": digest(b"pack")})})]


def test_nothing_is_downloaded_when_every_pack_is_here(tmp_path, monkeypatch):
    (tmp_path / "0.bin").write_bytes(b"pack")
    monkeypatch.setattr(survey_packs, "_download", lambda *_: pytest.fail("downloaded"))
    survey_packs.fetch("0" * 40, ["packs"], {"packs": (tmp_path, {"0.bin": digest(b"pack")})})


def test_only_packs_that_no_pin_names_are_removed(tmp_path):
    (tmp_path / "packs").mkdir()
    (tmp_path / "other").mkdir()
    for name in ("packs/0.bin", "packs/1.bin", "packs/audit.json", "other/1.bin"):
        (tmp_path / name).write_bytes(b"pack")
    survey_packs.remove_unpinned(tmp_path, {"packs/0.bin": digest(b"pack")})
    left = {p.relative_to(tmp_path).as_posix() for p in tmp_path.rglob("*") if p.is_file()}
    assert left == {"packs/0.bin", "packs/audit.json", "other/1.bin"}
