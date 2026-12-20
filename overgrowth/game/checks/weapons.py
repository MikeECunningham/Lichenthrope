"""Compare the production Rust catalog and unmodified Overdone reader."""
import os
import sys
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
GAME = HERE.parent / "src"
sys.path.insert(0, str(HERE.parents[1]))
from native.game_trace import fixture_deps
ROOT = HERE.parents[2]
FORK = Path(os.environ.get("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", FORK / "Build")).resolve()
STEAM = Path(os.environ.get("OVERGROWTH_DATA", Path.home() /
                            ".local/share/Steam/steamapps/common/Overgrowth/Data")).resolve()


def fixture(work):
    items = work / "Data/Items/Check"
    items.mkdir(parents=True)
    for name in ("zred", "aqua", "disabled"):
        (work / name).mkdir()
    xml = "weapon_categories.xml"
    def skin(name, rarity=1, reach="1", mass="1 kg", hands="1", order=False):
        nodes = '<range extend="0"/><range extend="{}"/>'.format(reach)
        if order:
            nodes = '<range extend="{}"/><range extend="0"/>'.format(reach)
        path = f"Data/Items/Check/{name}.xml"
        (work / path).write_text(
            '<item><type>weapon</type><label>knife</label>'
            '<appearance obj_path="Data/Objects/Weapons/flint_knife.xml"/>'
            f'<grip hands="{hands}"/><points><tip z="1" x="-0.0" y="3"/></points>'
            f'<physics mass="{mass}"/>{nodes}</item>')
        return f'<Skin id="{name}" label="{name}" path="{path}" rarity="{rarity}"/>'
    def category(name, record):
        return (f'<Category id="{name}" label="test" hand="off" price="dagger">'
                + record + '</Category>')
    def write(mod, body):
        (work / mod / xml).write_text('<WeaponCategories>'+body+'</WeaponCategories>')
    write("zred", category("zred.test", skin("base", 4) + skin("late", 2)
                          + skin("meters", mass="1 g") + skin("reversed", order=True))
          + '<Extend id="zred.test">' + skin("painted", 2, "1.0", "1.0 kg", "01") + '</Extend>')
    write("aqua", '<Extend id="zred.test">' + skin("early", 1)
          + skin("different", reach="2") + skin("hands", hands="2") + skin("bad", hands="1x")
          + skin("invalid", reach="1x") + '</Extend>' + category("other.test", skin("wrong")))
    write("disabled", category("disabled.hidden", skin("hidden")))


def main():
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        source = FORK / "Source/Online"
        # Supply private data paths, active mods and a log sink to both sides.
        original = (source / "weapon_categories.cpp").read_text()
        (work / "reference.inc").write_text(original[original.index("namespace WeaponCategories {"):])
        utility = (source / "online_utility.cpp").read_text()
        start = utility.index("bool OnlineUtility::IsSafeAssetPath(")
        (work / "asset.inc").write_text(utility[start:utility.index("\n}", start)+2]
                                        .replace("OnlineUtility::", ""))
        for name, target in (("game", GAME), ("view", GAME/"view"),
                             ("bindings", GAME/"online/bindings"),
                             ("weapon_categories", GAME/"online/weapon_categories"),
                             ("weapon_categories.rs", GAME/"online/weapon_categories.rs")):
            (work / name).symlink_to(target)
        (work / "check.rs").write_bytes((HERE / "weapons.rs").read_bytes())
        fixture(work)
        lib = work / "catalog.a"
        exe = work / "compare"
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O",
                        *fixture_deps(), work/"check.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX","c++"), "-std=c++17", "-O2", "-DTIXML_USE_STL",
                        "-I", work, "-I", FORK/"Source", "-I", FORK/"Libraries/tinyxml",
                        HERE/"weapons.cpp", lib, BUILD/"libtinyxml.a",
                        "-ldl", "-lm", "-pthread", "-o", exe], check=True)
        subprocess.run([exe, work, FORK, STEAM.parent], check=True, cwd=work)


if __name__ == "__main__":
    main()
