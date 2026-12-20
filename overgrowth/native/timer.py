from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Internal/timer.cpp"

def patch(source):
    if sha256(source.encode()).hexdigest() != "8aae23a1d7bc24308f5c69eaef5372563c2bd94b76d8737081b5543e0757dd1e":
        raise ValueError("Reconcile timer.rs with the new upstream Timer implementation")
    # Keep public fields (including addresses registered with AngelScript),
    # platform clocks and the constructor in their original translation unit.
    return (source[:source.index("void Timer::UpdateWallTime")] +
            Path(__file__).with_suffix(".inc").read_text() +
            source[source.index("Timer::Timer()"):])
