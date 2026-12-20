"""Use the source checkout as an oracle for challenge lobby / save documents.

Only timing-independent methods are included. A small test session supplies
the engine's storage, identity mapping, and the selected rates. The resulting
documents are compared byte for byte by the game crate's Rust tests.
"""
import json
import os
from pathlib import Path
from random import Random
import subprocess
import tempfile

from geometry import ROOT, SOURCE

PREAMBLE = r"""
#include <Online/challenge_scaling.h>
#include <Online/campaign_difficulty.h>
#include <JSON/json.h>
#include <iostream>
#include <memory>
#include <cstdlib>
void* og_malloc(size_t bytes, unsigned char) { return std::malloc(bytes); }
void og_free(void* p) { std::free(p); }
using ObjectID = int;
using CommonObjectID = int;
class SceneGraph;
"""
STUB = r"""
struct Online {
    std::shared_ptr<ChallengeRuntimeState> mode_challenge_state;
    void ResetModeChallenge() {
        mode_challenge_state = std::make_shared<ChallengeRuntimeState>();
    }
    int GetOriginalID(int id) const { return id; }
    std::string ModeChallengePayload() const;
    bool ReceiveModeChallenge(const std::string&, bool);
};
ChallengeScaling::Settings Settings(Online*) {
    ChallengeScaling::Settings settings;
    settings.retry_relief = .1;
    settings.win_gain = .05;
    settings.forced_win_gain = .1;
    return settings;
}
"""
MAIN = r"""
int main() {
    std::string line;
    while (std::getline(std::cin, line)) {
        Online session;
        const bool valid = session.ReceiveModeChallenge(line, true);
        if (session.mode_challenge_state || valid != session.ReceiveModeChallenge(line, false)) return 2;
        if (!valid) std::cout << "-\n";
        else std::cout << session.ModeChallengePayload();
    }
}
"""


def documents():
    yield {"version": 2}
    yield {"version": 3}
    yield {"version": 2, "pressure": None}
    yield {"version": 2.2}
    yield None
    yield []
    rng = Random(0x9207C)
    for i in range(512):
        base = {"version": 2, "pressure": rng.random(), "seconds": rng.random() * 100,
                "loop": i, "wipe_serial": 3, "combat_serial": 2**63 + i,
                "wipe_latched": bool(i % 2), "foes": [87, 14, 87, -1, None, 0, "discard"],
                "encounter": "turner|combat:1", "level": "turner",
                "wipes": ["wipe:1", "wipe:2", "wipe:1"],
                "completions": ["Dépôt", "A", "B\\C", "A"],
                "encounters": {"turner|combat:1": {
                    "wipes": 1, "won": False, "relief": .0625, "award": 0},
                    "turner|combat:0": {
                        "wipes": 1, "won": True, "relief": 0, "award": .05}}}
        sample = {"level": "turner", "pressure": rng.random() - .1,
                  "base": rng.choice([-1., .5, rng.random()]),
                  "humans": 1 + i % 12, "bots": i % 6,
                  "stats": True, "ai": True, "armor": False, "weapons": True}
        if i % 3:
            sample["ai_rate"] = i % 5
        yield base
        base["enemy_difficulty"] = sample
        yield base
        for _ in range(4):
            for record in (base, sample, base["encounters"]["turner|combat:1"]):
                key = rng.choice(list(record))
                previous = record[key]
                record[key] = rng.choice([None, True, False, "?", -1, 0, 1, 4.0, 1.5,
                                          2**32, 2**63, {}, []])
                if record is base and key == "pressure" and record[key] is None:
                    record[key] = 2
                yield base
                record[key] = previous


def main():
    upstream = (SOURCE / "Online/challenge_runtime.cpp").read_text()
    structure = upstream[upstream.index("struct ChallengeRuntimeState {"):upstream.index("namespace {")]
    methods = upstream[upstream.index("std::string Online::ModeChallengePayload() const {"):]
    with tempfile.TemporaryDirectory() as root:
        work = Path(root)
        source = work / "reference.cpp"
        source.write_text(PREAMBLE + structure + STUB + methods + MAIN)
        exe = work / "reference"
        subprocess.run([os.getenv("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                        "-fno-fast-math", "-fno-strict-aliasing", "-I", SOURCE, source,
                        SOURCE / "Online/challenge_scaling.cpp", SOURCE / "JSON/jsoncpp.cpp",
                        "-o", exe], check=True)
        corpus = [json.dumps(v, separators=(",", ":")).encode() for v in documents()]
        result = subprocess.check_output([exe], input=b"\n".join(corpus) + b"\n", timeout=50)
        expected = result.splitlines()
        assert len(expected) == len(corpus)
        oracle = work / "cases"
        oracle.write_bytes(b"".join(x + b"\t" + y + b"\n" for x, y in zip(corpus, expected)))
        run = subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                              "-p", "lichenthrope-game", "--lib", "--", "--exact",
                              "online::challenge_runtime::session::tests::reference_documents"],
                             cwd=ROOT, env={**os.environ, "LICH_SCALING_CASES": str(oracle)},
                             capture_output=True, text=True)
        if run.returncode or "1 passed" not in run.stdout:
            raise RuntimeError(run.stderr[-3200:] + run.stdout[-3600:])
        print(f"{len(corpus)} challenge documents matched ({expected.count(b'-')} rejected)")


if __name__ == "__main__":
    main()
