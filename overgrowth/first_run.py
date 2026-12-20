"""Start the client from an empty working directory with no existing settings, paths or mod list."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager

import sdk

PROJECT = Path(__file__).resolve().parents[1]
FORK = sdk.reference().resolve()
sys.path.insert(0, str(FORK / "Tools"))
from ogmp import instance, scenarios
from ogmp.mode_settings_suite import _code, _probe

BINARY = Path(os.environ.get("LICH_TEST_CLIENT", PROJECT / "target/release/lichenthrope-client")).resolve()
OUTPUT = PROJECT / "target/first-run"
OUTPUT.mkdir(parents=True, exist_ok=True)
instance.RUN_DIR = str(OUTPUT)
session = instance.Instance("fresh", index=76)
env = os.environ.copy()
env.pop("OVERGROWTH_DATA", None)
env["ALSOFT_DRIVERS"] = "null"
env["OGMP_VIRTUAL_CONTROLLERS_ONLY"] = "1"

# Only alter the display for this process. No pre-generated config, forced
# mod activation, --working-dir, --game-data or --write-dir.
args = [BINARY, "--test-bridge", str(session.port), "--no-dialogues",
        "--config", "fullscreen: 0\nscreenwidth: 1280\nscreenheight: 720\n"]


@contextmanager
def launch(home, log_name):
    session.bridge = None
    env["XDG_DATA_HOME"] = home
    session.writedir = str(Path(home) / "Lichenthrope") + "/"
    fd = instance._linux_window_isolation(str(OUTPUT), env)
    try:
        with (OUTPUT / log_name).open("w") as log:
            session.process = subprocess.Popen(
                args, cwd=home, env=env, stdin=subprocess.DEVNULL,
                stdout=log, stderr=subprocess.STDOUT,
                pass_fds=(() if fd is None else (fd,)),
            )
    finally:
        if fd is not None:
            os.close(fd)
    try:
        session.bridge = instance.Bridge(session.port).connect(timeout=120, alive=session.alive)
        time.sleep(3)
        yield
        errors = scenarios.script_errors(session)
        assert not errors, errors
    finally:
        if session.bridge:
            try:
                session.bridge.call("quit", timeout=8)
            except Exception as exc:
                print(f"Shutdown RPC failed: {exc}", file=sys.stderr)
            finally:
                session.bridge.close()
        try:
            session.process.wait(timeout=15)
        except subprocess.TimeoutExpired:
            session.process.kill()
            session.process.wait()
    assert session.process.returncode == 0
    assert Path(session.writedir, "Data/config.txt").is_file()


def read_settings():
    return _probe(session, 'GetConfigValueString("difficulty_preset") + "|" + '
                           'GetConfigValueString("overall") + "|" + '
                           'GetConfigValueString("roundtrip_label") + "|" + '
                           'GetConfigValueInt("roundtrip_number")')


with tempfile.TemporaryDirectory(dir=OUTPUT) as home:
    with launch(home, "console.log"):
        dest = OUTPUT / "menu.png"
        dest.unlink(missing_ok=True)
        assert session.capture(dest)
        for key, labels in [
            ("difficulty_preset", ["Casual", "Hardcore", "Expert"]),
            ("overall", ["Low", "Reduced", "Medium", "High"]),
        ]:
            assert _probe(session, f'GetConfigValueOptions("{key}").length()') == str(len(labels))
            for i, label in enumerate(labels):
                assert _probe(session, f'GetConfigValueOptions("{key}")[{i}]') == label
        _code(session, """
            SetConfigValueString("difficulty_preset", "Casual");
            SetConfigValueString("overall", "Low");
            SetConfigValueString("roundtrip_label", "profile with spaces: test 19");
            SetConfigValueInt("roundtrip_number", -902);
            SaveConfig();
        """)
        first = read_settings()
        assert first == "Casual|Low|profile with spaces: test 19|-902", first
    with launch(home, "restart.log"):
        again = read_settings()
        assert again == first, (first, again)
    print("Fresh start, graphics and difficulty presets, save and restart", dest)
