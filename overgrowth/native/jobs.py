"""Keep the public Jobs interface and the native thread safety guard."""
from pathlib import Path
from hashlib import sha256

SOURCE = "Source/Threading/job_system.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "b50b4c270248f848532f04565e2ba2159103c0c2452d0977b6d444e496c31462":
        raise ValueError("Recheck the Bevy task pool adapter against Jobs")
    header = source[:source.index("#if defined(_M_X64)")]
    violation = source[source.index("namespace detail {"):source.index("double TakeWorkerBusyMs()")]
    return (header + Path(__file__).with_suffix(".inc").read_text() +
            violation.replace(" << t_index ", " << ThreadIndex() ") + "} // namespace Jobs\n")
