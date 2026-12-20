"""Compare the release script ABI and random sequence against the original."""
import sys
from game_trace import compare
from script_units import UNITS

if __name__=="__main__":
    compare("attack",{"attack_script":UNITS["attack_script"]},
            modules=["host_abi","movement","random"],
            sources=["host_abi","attack_abi"],sanitize="--sanitize" in sys.argv)
