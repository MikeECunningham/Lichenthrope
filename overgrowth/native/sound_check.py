"""Construct live audio descriptions and packets against both implementations."""
import sys
import audio_units
import message_units
import wire_units
from game_trace import compare

if __name__ == "__main__":
    nested = dict(message_units.UNITS, **wire_units.UNITS)
    # The C++ caller still supplies the base class to its four raw buffer
    # message types. The Rust packet store has no C++ inheritance.
    nested["messages"] = {name: digest for name, digest in nested["messages"].items()
                          if name not in ("Online/Message/online_message_base", "Online/online_datastructures")}
    compare("sound",dict(audio_units.UNITS,**nested), modules=["host_abi","movement","transport"],
            isolated=("Sound/soundplayinfo",), nested=nested, sources=["host_abi","network_trace_abi","sound_abi","object_message_abi","param_message_abi","data_message_abi","membership_abi","edit_message_abi","session_abi"],
            wrap=["_ZNK10SoundGroup14GetMaxDistanceEv","_ZNK10SoundGroup14GetNumVariantsEv",
                  "_ZNK10SoundGroup8GetDelayEv","_ZNK10SoundGroup9GetVolumeEv","_Z15SDL_TS_GetTicksv"],
            sanitize="--sanitize" in sys.argv)
