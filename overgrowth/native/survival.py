"""Only redirect the exact bundled Survival script. Edited mods keep their own director."""
from hashlib import sha256

_DIGEST = "186a4dbf46acc8efb57f51a990cc360bce2c384db95d8c2048df5fb542c76ba0"


def write(root, out):
    path = root / "Data/Mods/og-online-survival/Data/Scripts/survival.as"
    print(f"cargo:rerun-if-changed={path}")
    original = path.read_bytes() if path.is_file() else b""
    if sha256(original).hexdigest() != _DIGEST:
        # The bundled mod is optional. Never patch a different version.
        original = b""
    lines = original.decode().splitlines(keepends=True)

    def replace(first, last, code):
        text = code + "\n"
        assert text.count("\n") <= last-first+1
        lines[first-1:last] = [text + "\n"*(last-first+1-text.count("\n"))] + [""]*(last-first)

    if original:
        replace(170, 172, "    return LichWaves(number);")
        replace(391, 397, "    return LichWaveBudget(number,wave,members,total_waves);")
        replace(407, 417, "    return LichCrowding(already_planned,members,number);")
        replace(433, 433, "    return LichWaveSeed(seed,number,wave);")
        replace(501, 590, """    array<int> rows;
    LichPlanWave(seed,number,wave,members,credits,options,total_waves,rows);
    array<Raider@> result;
    for (uint i=0;i<rows.length();i+=4) {
        Raider@ r=Raider();
        r.team=team; r.slot=int(result.length());
        r.kind=rows[i]; r.weapon=rows[i+1]; r.upgrades=rows[i+2]; r.squad=rows[i+3];
        result.insertLast(r);
    }
    return result;
}

// Snapshot each eliminated team's outstanding rows before despawn removes
// them. A pending spawn or living opponent prevents a free wave credit.
void CreditFinalClears(Wave@ w) {
    for (uint i=0;i<eliminated.length();++i) {
        int team=eliminated[i];
        uint remaining=0, down=0;
        for (uint j=0;j<w.remaining.length();++j) {
            Raider@ r=w.remaining[j];
            if (r.team!=team) continue;
            ++remaining;
            if (r.id>=0 && MovementObjectExists(r.id) &&
                ReadCharacterID(r.id).GetIntVar("knocked_out")!=0) ++down;
        }
        if (LichDefeatedClear(remaining,down)) ++ScoreFor(team).waves;
    }""")
        for line in (1134, 1203):
            assert "Wave@ w = waves[i]" in lines[line-1]
            replace(line, line, "        Wave@ w = waves[i]; CreditFinalClears(w);")
    for name, data in (("stock_survival.as", original), ("survival.as", "".join(lines).encode())):
        dest = out / name
        if not dest.exists() or dest.read_bytes() != data:
            dest.write_bytes(data)
