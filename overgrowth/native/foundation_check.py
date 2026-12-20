"""Exercise direct services as seen by the original engine callers."""
import sys
from game_trace import compare
from foundation_units import UNITS

if __name__ == "__main__":
    # This fixture exercises the base utilities directly. Both task
    # schedulers have their own worker-count and physics tests and depend
    # on the full Bevy / Bullet runtime.
    utilities = {k: v for k, v in UNITS.items() if k not in ("jobs", "bullet_jobs")}
    compare("foundation",utilities,modules=["host_abi"],sources=["host_abi"],
            sanitize="--sanitize" in sys.argv)
