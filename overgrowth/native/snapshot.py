"""Use Rust for CharSnapshot records and active playback, retaining deque ownership."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/char_snapshot.cpp"
_UPSTREAM = "e592b420f1fc30df4bbaea85f1482a15ffe8329297e630d5f274e7563acdf687"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the snapshot protocol before building")
    start = source.index("namespace {\n\ntemplate <typename T>")
    clear = source.index("void Buffer::Clear()", start)
    interval = source.index("double Buffer::IntervalMs()", clear)
    bounds = source.index("bool Buffer::SourceTimeRange(", interval)
    position = source.index("bool Buffer::PositionAt(", bounds)
    end = source.index("}  // namespace CharSnapshot", position)
    return (source[:start] + Path(__file__).with_suffix(".inc").read_text() + "\n" +
            source[clear:interval] + source[bounds:position] + source[end:])
