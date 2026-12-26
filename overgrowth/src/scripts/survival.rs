// Portions copyright 2022 Wolfire Games LLC, modified by Overgrowth Online
// contributors and Overdone. SPDX-License-Identifier: Apache-2.0
// Each pair is an exact AngelScript fragment and the binding to the Rust
// implementation. Whitespace is significant, including trailing newlines.
Group {
    name: b"survival.as",
    label: "survival",
    rules: &[
    // Canvas textures are local GPU resources, deliberately excluded from
    // checkpoints. Repaint the restored text without ticking the director.
    (b"void UpdateScoreboard() {", b"void UpdateScoreboard(bool force = false) {"),
    (b"if (score_text == next) return;", b"if (!force && score_text == next) return;"),
    (b"    if (line != status_text) {", concat!(
        "    PaintStatusText(line, false); } ",
        "void PaintStatusText(const string &in line, bool force) { ",
        "if (force || line != status_text) {"
    ).as_bytes()),
    (b"        if (height != status_canvas_height) {", b"        if (force || height != status_canvas_height) {"),
    (b"void DrawGUI() {", concat!(
        "void DrawGUI() { if (LichRefreshSurvivalHUD()) { ",
        r#"if (score_id >= 0 && score_text != "") UpdateScoreboard(true); "#,
        r#"else if (text_id >= 0 && status_text != "") PaintStatusText(status_text, true); }"#
    ).as_bytes()),
    // A knockout can coincide with defeat. Count the final wave before the
    // defeated team's actors are removed, without changing source line numbers.
    (b"void BeginDefeat() {", concat!(
        "void CreditFinalClears(Wave@ w) { ",
        "for (uint i=0;i<eliminated.length();++i) { ",
        "int team=eliminated[i]; uint remaining=0, down=0; ",
        "for (uint j=0;j<w.remaining.length();++j) { ",
        "Raider@ r=w.remaining[j]; if (r.team!=team) continue; ++remaining; ",
        "if (r.id>=0 && MovementObjectExists(r.id) && ",
        r#"ReadCharacterID(r.id).GetIntVar("knocked_out")!=0) ++down; } "#,
        "if (!continuous && LichDefeatedClear(remaining,down)) ++ScoreFor(team).waves; } } ",
        "void BeginDefeat() {"
    ).as_bytes()),
    (r###"        Wave@ w = waves[i];
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (Up(r.id)) continue;
"###.as_bytes(), r###"        Wave@ w = waves[i]; CreditFinalClears(w);
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (Up(r.id)) continue;
"###.as_bytes()),
    (r###"        Wave@ w = waves[i];
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (eliminated.find(r.team) >= 0) {
"###.as_bytes(), r###"        Wave@ w = waves[i]; CreditFinalClears(w);
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (eliminated.find(r.team) >= 0) {
"###.as_bytes()),
    ],
}
