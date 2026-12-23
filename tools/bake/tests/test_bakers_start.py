"""The bakers run as scripts of their own (`uv run --script`), where this package is not installed:
each has to put it on the path itself. The other tests run where it is installed and can't tell."""

from pathlib import Path
import subprocess
import sys

BAKERS = Path(__file__).resolve().parents[2] / "bakers"

# Imports each script named, one line of output for each that can't find this package. Isolated
# from the site's packages; whatever else is missing is a stand-in.
CHILD = """
import importlib.machinery, runpy, sys
from unittest.mock import MagicMock

class StandIn:
    def find_spec(self, name, path=None, target=None):
        if name.split(".")[0] != "timefly_bake":
            return importlib.machinery.ModuleSpec(name, self, is_package=True)
    def create_module(self, spec):
        module = MagicMock(name=spec.name)
        module.__path__, module.__spec__ = [], spec
        return module
    def exec_module(self, module):
        pass

sys.meta_path.append(StandIn())
clean = list(sys.path)
for script in sys.argv[1:]:
    sys.path[:] = [script.rsplit("/", 1)[0], *clean]
    for name in [m for m in sys.modules if m.split(".")[0] == "timefly_bake"]:
        del sys.modules[name]
    ours = [m for m, module in sys.modules.items() if "/bakers/" in str(getattr(module, "__file__", ""))]
    for name in ours:
        del sys.modules[name]
    try:
        runpy.run_path(script, run_name="imported")
    except ModuleNotFoundError as e:
        if "timefly_bake" in str(e):
            print(script, e)
    except Exception:
        pass  # A stand-in gave it something it can't use, past its imports of this package.
"""


def test_each_baker_finds_this_package():
    # bake_regional_captions.py's command sets PYTHONPATH.
    scripts = [
        str(p)
        for p in sorted(BAKERS.glob("*.py"))
        if "from timefly_bake" in p.read_text() and p.name != "bake_regional_captions.py"
    ]
    assert len(scripts) > 40
    out = subprocess.run(
        [sys.executable, "-I", "-S", "-c", CHILD, *scripts],
        capture_output=True,
        text=True,
        timeout=300,
    )
    assert out.returncode == 0, out.stderr
    assert not out.stdout, f"no timefly_bake on the path:\n{out.stdout}"
