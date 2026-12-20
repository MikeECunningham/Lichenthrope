// In a cooperative run, team one gets a supply roll every 15 seconds.
// Each roll is keyed to this compiled program, tick, actor and call site.
void OnTick() {
    if (team != 1 || !alive || tick % (15 * HZ) != 0)
        return;
    int draw = rand(100);
    if (draw < 50) {
        bool badly_hurt = hp * 2 < max_hp || bleed < 500;
        int aid = 35;
        if (badly_hurt) aid *= 3;
        Mend(aid);
    } else if (draw < 90) {
        uint payment = 20u;
        if (battery >= 3) payment += 10u;
        Experience(int(payment));
    } else {
        Haste(1);
        Damage(1);
    }
}

// Early batteries reward even a single kill. Later on, a simultaneous
// double knockout earns a larger bonus than two separate eliminations.
void OnKill() {
    if (team != 1)
        return;
    int bounty = 10 * kills;
    if (battery <= 2) bounty += 10;
    if (kills > 1) {
        bounty += 25;
        if (alive && !armed)
            Armor(1);
    }
    Experience(bounty);
}
