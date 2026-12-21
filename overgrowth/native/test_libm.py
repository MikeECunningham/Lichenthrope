"""Select exactly the math features used by the release client."""
from functools import cache
from check_crates import libraries, links


@cache
def _physics():
    # Same pinned, force-soft-floats dependency as the client. No game assets.
    return libraries("lichenthrope-physics", "--no-default-features")


def pinned_libm():
    path, = _physics()["libm"]
    return path


def physics_dependencies():
    """Resolve the exact dependency set for the standalone SDK harnesses."""
    return pinned_libm(), links(_physics(), "lichenthrope_storage", "bevy_tasks")
