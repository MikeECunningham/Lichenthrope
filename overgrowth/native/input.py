"""Use Rust for physical bindings, device routing and per-action input state."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/UserInput/input.cpp"
_UPSTREAM = "c315c37a58be18b26079df245a1b0bf8e332d89b7ab9b85b5497c99f0b556635"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the input port before building")
    start = source.index("namespace {\nvoid PlayerInputKeyDown(")
    keep = source.index("std::map<std::string, Input::InjectedKey>& Input::InjectedKeysForController(")
    inject = source.index("void Input::ApplyInjectedInput(")
    join = source.index("void Input::RecordKeyboardJoinEvent(")
    bind = source.index("void Input::ProcessBindings(")
    poll = source.index("void Input::ProcessControllers(")
    return (source[:start] + source[keep:inject] + Path(__file__).with_suffix(".inc").read_text()
            + "\n" + source[join:bind] + source[poll:])
