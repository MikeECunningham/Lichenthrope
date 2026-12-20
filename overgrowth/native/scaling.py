"""Replace ChallengeScaling calculations while keeping its external C++ ABI."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/challenge_scaling.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "8d00e8280a7b7ced029002f26bee7555c9677a0d27a02a1bb14da9959435b58f":
        raise ValueError("Reconcile ChallengeScaling with scaling.rs")
    return Path(__file__).with_suffix(".inc").read_text()
