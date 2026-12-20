
// Compiled by network.py with the checkout's host policy, type indices
// and delivery rules. No transport objects or game sessions are created.
struct LichRoute {
    int lane;
    bool reliable, flush;
};
extern "C" {
    int lich_host_only(uint16_t);
    LichRoute lich_message_route(uint16_t, bool, bool);
}

int main() {
    for (int type = 0; type < count; ++type) {
        if (lich_host_only(type) != int(HostOnlyMessage(type))) {
            std::fprintf(stderr, "Host-only classification differs for message %d\n", type);
            return 1;
        }
        for (bool last : {false, true}) {
            for (bool reliable : {false, true}) {
                const auto route = lich_message_route(type, reliable, last);
                if (route.lane != MessageLane(type) || route.reliable != (reliable && route.lane != 2) ||
                    route.flush != (last || ImmediateControl(type))) {
                    std::fprintf(stderr, "Delivery policy differs for message %d\n", type);
                    return 2;
                }
            }
        }
    }
    std::printf("Native and Rust policy agree for %d message types and all delivery options.\n", count);
}
