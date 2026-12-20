"""Use Rust for online monotonic time, ping samples, and peer clock estimates."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/clock_sync.cpp"
_UPSTREAM = "8c7a3462e4becdeaed6e2ab583d3ace1502ad35055cc8be9335c5335dc2d386d"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the peer clock port before building")
    return source[:source.index("#include <algorithm>")] + Path(__file__).with_suffix(".inc").read_text()
