string GetTypeString() { return "test_volume"; }
void Init() {}
void SetParameters() {
    params.AddInt("entries", 0);
    params.AddInt("exits", 0);
}
void HandleEvent(string event, MovementObject@ actor) {
    if (event == "enter")
        params.SetInt("entries", params.GetInt("entries") + 1);
    if (event == "exit")
        params.SetInt("exits", params.GetInt("exits") + 1);
}
void Update() {
    if (!LichInTick()) return;
    // Tick 80 is saved with both boxes removed from the query world.
    if (LichTick() == 64) hotspot.SetCollisionEnabled(false);
    if (LichTick() == 86) hotspot.SetCollisionEnabled(true);
}
