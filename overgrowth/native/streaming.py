"""Called after regroup.py checks and adapts the same online.cpp."""
from hashlib import sha256
import os
import stream_actions
import transport
from pathlib import Path

HERE = Path(__file__).resolve().parent


def patch(source):
    root = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[2] / "overgrowth-online"))
    policy = root / "Source/Online/network_scheduling.h"
    print(f"cargo:rerun-if-changed={policy}")
    if sha256(policy.read_bytes()).hexdigest() != "d4d91a04f9c4feed432d26e24a7be5f44c593bfb6151cf6e15452d59a21da7ed":
        raise ValueError("Review bandwidth policy changes against streaming.rs")

    def replace(start, end, replacement):
        nonlocal source
        begin = source.index(start)
        source = source[:begin] + replacement + source[source.index(end, begin):]

    replace("namespace {\nconst double kStreamCaptureMs", "void Online::StreamCharacters",
            (HERE / "streaming.inc").read_text() + "\n")
    replace("    if (now >= stream_next_capture_ms)", "        for (Object* o : sg->movement_objects_)",
            "    if (lich_stream_capture(now, &stream_next_capture_ms)) {\n")
    replace("            bool all_morphs = owned.captures", "            CharSnapshot::Frame frame;", "")
    replace("            bool morphs_moved = all_morphs;", "                ++snapshot_idle_skips;", """            bool refresh;
            size_t kept = lich_stream_morphs(&owned.captures, frame.morphs.data(), frame.morphs.size(),
                                              owned.sent_morphs.data(), &refresh);
            if (!refresh && kept == 0 && owned.has_last && CharSnapshot::Similar(frame, owned.last_sent)) {
""")
    replace("            size_t kept = 0;", "            frame.morphs.resize(kept);", "")
    replace("    struct ViewInterest {", "void Online::ReceiveSnapshots",
            (HERE / "stream_send.inc").read_text() + "\n")
    replace("void Online::ReceiveSnapshots", "// Overgrowth Online, Phase 4: a message about a character",
            (HERE / "stream_receive.inc").read_text() + "\n")
    replace("                            bool changed = previous == item_stream_sent.end();",
            "                                Send<OnlineMessages::ItemUpdate>", """                            const bool first = previous == item_stream_sent.end();
                            if (lich_item_due(transform.entries, first ? nullptr : previous->second.transform.entries,
                                              first ? 0.0 : OnlineClockMs() - previous->second.sent_ms)) {
""")
    return transport.patch(stream_actions.patch(source), root)
