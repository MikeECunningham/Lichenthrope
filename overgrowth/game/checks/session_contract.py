"""Compare whole Rust session declarations with the original Overdone parser."""
import os
from pathlib import Path
from random import Random
import subprocess
import tempfile
from xml.etree import ElementTree as XML

from geometry import ROOT, SOURCE, HERE


def original(work):
    mod = SOURCE / "Internal/modloading"
    text = mod.with_suffix(".cpp").read_text()
    decl = mod.with_suffix(".h").read_text()
    ids = (SOURCE / "Internal/modid.h").read_text()
    pvp = (SOURCE / "Online/pvp_settings.cpp").read_text()
    parser = text[text.index("std::string SessionAttribute("):text.index("bool SessionContractLocked(")]
    limits = [line for line in ids.splitlines()
              if line.startswith(("static const size_t MOD_ID_MAX_LENGTH", "static const size_t MOD_VERSION_MAX_LENGTH"))]
    members = decl[decl.index("    struct LobbySetting {"):decl.index("    struct MenuItem {")]
    names = pvp[pvp.index("const std::map<string, string> names ="):pvp.index("const int inherit")]
    mode = next(line for line in pvp.splitlines() if line.startswith("bool IsMode("))
    (work / "original.inc").write_text("\n".join([
        *limits, "class ModInstance { public:", members, "};",
        "namespace PvPRules { using std::string;", names, mode, "}", parser]))
    queries = text[text.index("std::vector<std::string> ModInstance::GetFileCollisions("):
                   text.index("ModValidity ModInstance::GetValidity(")]
    queries += text[text.index("bool ModLoading::IsActive(ModID sid)"):
                    text.index("ModInstance::Campaign ModLoading::GetCampaign(")]
    (work / "session.inc").write_text(members)
    (work / "queries.inc").write_text(queries)
    lib = SOURCE.parent / "Libraries"
    tiny = lib / "tinyxml"
    subprocess.run([os.getenv("CXX", "c++"), "-O2", "-ffp-contract=off", "-fno-fast-math",
                    "-std=c++17", "-fPIC", "-shared", "-DTIXML_USE_STL", "-DLINUX", "-DPOSIX",
                    "-I", SOURCE, "-I", tiny, "-I", lib, "-I", work,
                    "-I", lib.parent / "Projects/LinuxInclude", HERE / "session_contract.cpp", HERE / "provider_cases.cpp",
                    *[tiny / f"{src}.cpp" for src in ["tinystr", "tinyxml", "tinyxmlerror", "tinyxmlparser"]],
                    "-Wl,-z,defs", "-o", work / "reference.so"], check=True)


def corpus():
    def case(body="", provider="snow", attrs="", duplicate=False):
        second = "<Session/>" if duplicate else ""
        return provider, "3.5-beta", f"<Mod><Session {attrs}>{body}</Session>{second}</Mod>"

    for file in sorted((SOURCE.parent / "Data/Mods").glob("*/mod.xml")):
        mod = XML.parse(file).getroot()
        node = mod.find("Session")
        if node is not None:
            yield (mod.findtext("Id"), mod.findtext("Version"),
                   "<Mod>" + XML.tostring(node, encoding="unicode") + "</Mod>")
    yield case()
    yield case(duplicate=True)
    for feature in ["ctf", "survival", "scaling", "progression", "other", "", "@", "a"*32, "a"*33]:
        for provider in ["snow", "og-online-" + feature]:
            yield case(provider=provider, attrs=f'feature="{feature}"')
    for n in [0, 1, 32, 33, 34, 64, 65, 66]:
        yield case(f'<OnlineAdapter mod="{"a"*n}" version="2"/>')
        yield case(f'<OnlineAdapter mod="mod" version="{"b"*n}"/>')
        yield case(f'<Rule key="{"x"*n}" value="0"/>')
        yield case(attrs=f'network_version="{"z"*n}"')
    for n in [63, 64, 65, 127, 128, 129]:
        yield case(''.join(f'<Rule key="n{i}" value="{i}"/>' for i in range(n)))
        yield case('<OnlineAdapter mod="m" version="1"/>' * n)
        yield case(''.join(f'<LobbySetting key="snow.x{i}" type="seed" label="test"/>' for i in range(n)))
    for n in [0, 1, 2, 31, 32, 33]:
        yield case('<LobbySetting key="snow.menu" label="options">' +
                   '<Choice>x</Choice>' * n + '</LobbySetting>')
    yield case('<OnlineAdapter mod="snow" version="1"/>')
    yield case('<Rule key="a" value="4"/><Rule key="a" value="2"/>')
    yield case('<LobbySetting key="snow.a" depends_on="snow.b" label="A" type="seed"/>'
               '<LobbySetting key="snow.b" depends_on="snow.a" label="B" type="seed"/>')
    yield case('<LobbySetting key="snow.a" label="A" type="seed"/>' * 2)
    rng = Random(721413)
    pick = rng.choice
    for i in range(7500):
        if i % 5 == 0:
            number = pick(["-0", "+123", "1e3", " 0x9p3", "0x1p-330", "NaN", "-Infinity",
                           "", "0", "0 ", "100000", "100000.01", "1e+9999", "-0.00002",
                           str(rng.random() * 50000)])
            yield case(f'<Rule key="factor" value="{number}"/><Rule key="early" value="1.25"/>')
        elif i % 5 == 1:
            hooks = pick(["true", "false", "", "TRUE", "0"])
            target = pick(["multi-mod", "snow", "name_3", "Name", "game.a"])
            yield case(f'<OnlineAdapter mod="{target}" host_level_hooks="{hooks}" version="3.3"/>')
        else:
            provider = pick(["snow", "og-online-survival", "og-online-progression", "og-online-scaling"])
            row = XML.Element("LobbySetting", key=provider + ".weather", label="Weather & wind")
            names = {
                "placement": ["difficulty", "team", "unknown", ""],
                "type": ["seed", "", "other"],
                "path": ["", "/bar", "a/", "a//b", "a/b", "x"*192, "x"*193],
                "description": ["hello", "a"*512, "a"*513],
                "trait": ["true", "", "false", "True"],
                "live": ["true", "", "false", "True"],
                "default": ["0", "1", "2", "-1", "bad", "0.9", " +1tail", "2147483647"],
                "even_default": ["0", "1", "2", "-1", "foo"],
                "modes": ["pvp", "sandbox,arena", "unknown", "deathmatch,ctf,blade",
                          "campaign,", "arena,,pvp", "pvp, pvp", "survival"],
                "key": ["survival_seed", "progression", "progression_x", "challenge_time",
                        "progression_x.y", "challenge_performance_rate", "other.menu", provider + "."],
                "label": ["", "b"*96, "b"*97],
                "depends_on": ["", "snow.absent", provider + ".weather"],
            }
            for name in rng.sample(list(names), rng.randrange(1, 5)):
                row.set(name, pick(names[name]))
            common = ["Off", "On"]
            extra = [None] if rng.randrange(2) else []
            if i % 9 == 0:
                common = pick([["A"], ["A", ""], ["X", "Y"*97], [None, "A", "B"]])
            if row.get("type") != "seed" or i % 2 == 0:
                for name in common + extra:
                    choice = XML.SubElement(row, "Choice")
                    if name is None:
                        choice.set("modes", "survival")
                    choice.text = "Extra" if name is None else name
            yield case(XML.tostring(row, encoding="unicode"), provider)


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        original(work)
        with (work / "cases").open("w") as stream:
            for entry in corpus():
                stream.write("\t".join(item.replace("\n", " ") for item in entry) + "\n")
        run = subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                              "-p", "lichenthrope-game", "--lib", "--", "--nocapture", "--test-threads=1",
                              "internal::modloading::"],
                             cwd=ROOT, env={**os.environ, "LICH_CONTRACT_REFERENCE": str(work)},
                             capture_output=True, text=True)
        if run.returncode or run.stdout.count("Compared ") != 2:
            raise RuntimeError(run.stderr[-2600:] + run.stdout[-3700:])
        for line in run.stdout.splitlines():
            if "Compared " in line:
                print(line[line.index("Compared "):])


if __name__ == "__main__":
    main()
