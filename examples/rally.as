// A shared rule for objective play. Recover health once a second when
// grounded. At less than a quarter health the rally is twice as strong.
void OnTick() {
    if (!alive || !grounded || tick % HZ != 0)
        return;

    bool injured = hp < max_hp || bleed < 1000;
    if (injured) {
        int aid = 16;
        if (hp * 4 < max_hp || bleed < 250)
            aid *= 2;
        if (carrier || vip)
            aid += 8;
        Mend(aid);
    }
}

// A takedown counts once. A simultaneous trade still grants experience,
// but permanent armor is awarded only if the player survived the exchange.
void OnKill() {
    const int per_kill = 35;
    Experience(kills * per_kill);
    if (alive && armor < 20) {
        int gain = kills * 2;
        if (armor + gain > 20)
            gain = 20 - armor;
        Armor(gain);
    }
}
