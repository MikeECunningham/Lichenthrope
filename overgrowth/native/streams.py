"""Replace gameplay generators only. Keep profile and migration entropy."""
from hashlib import sha256
from pathlib import Path
import economy
import spawn
import objectives

SOURCES = {
    "lobby_settings": (0, "3d888d598568ac3f653cdb188be3a4793808bb673943a978bb0f89e588876073"),
    "match_score": (1, "f7515c030e89e9a2bd7280e55954b1ba1e3882816aba5947ae53aa03a5518bef"),
    "friendly_progression": (2, "b394c3e4391e9894690880118343325e9e6c22634834d5df5abaa9aa77fd031a"),
    "pvp_rules": (3, "84879b004f9173e7834edd91d79d004fcd98c591480ecfdf21d47c1e7dd1d93b"),
}


class Generator:
    def __init__(self, name, root):
        self.SOURCE = f"Source/Online/{name}.cpp"
        self.domain, self.digest = SOURCES[name]
        self.root = root

    def patch(self, source):
        if sha256(source.encode()).hexdigest() != self.digest:
            raise ValueError(f"Review random stream use in {self.SOURCE}")
        if self.domain == 1:
            path = self.root / "Source/Online/match_objectives.inl"
            print(f"cargo:rerun-if-changed={path}")
            include = path.read_text()
            if sha256(include.encode()).hexdigest() != "3daaac92db1bade5b288186aa3e3014dd720f1c5a3088e2801d63e49653bf3b0":
                raise ValueError("Review match objective shuffling")
            source = source.replace('#include "match_objectives.inl"', include)
            source = spawn.match(source, self.root)
            source = objectives.patch(source)
        if self.domain == 3:
            front = Path(__file__).with_name("pvp.inc").read_text()
            back = Path(__file__).with_name("pvp_runtime.inc").read_text()
            scene = source[source.index("void FilterMapWeapons("):source.index("void Reset()")]
            scene = scene.replace('cats[i - 1].shop && !Weapon(i).empty() && (filter == 1 || filter == i + 1 || (filter < 0 && -filter != i))',
                                  'lich_pvp_weapon(filter, i, cats[i - 1].shop && !Weapon(i).empty())')
            scene = scene.replace('    std::uniform_int_distribution<size_t> pick(0, pool.size() - 1);', '')
            scene = scene.replace('pool[pick(rng)]', 'pool[rng.use([&](LichTwister* s){return lich_pvp_pick(s, pool.size());})]')
            scene = scene.replace('cat != &cats[-filter - 1]', '(filter < -int(cats.size()) || cat != &cats[-filter - 1])')
            source = source[:source.index("struct Layers {")] + front + scene + back
        if self.domain == 2:
            source = economy.progression(source, self.root)
        assert source.count("std::random_device{}()") == 1
        code = source.replace("std::mt19937", "LichGameRandom").replace(
            "std::random_device{}()", str(self.domain))
        return Path(__file__).with_suffix(".inc").read_text() + code
