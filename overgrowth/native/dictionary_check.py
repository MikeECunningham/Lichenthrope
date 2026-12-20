"""Exercise script literals, the garbage collector and C++ dictionary ABI."""
import sys
from game_trace import compare, ROOT, HERE
import dictionary

if __name__=="__main__":
    unit=ROOT/dictionary.SOURCE
    name=(HERE.parent/"target"/"dictionary-check"/"binding")
    name.parent.mkdir(parents=True,exist_ok=True)
    code=dictionary.patch(unit.read_text()).replace('#include "scriptdictionary.h"',f'#include "{unit.parent}/scriptdictionary.h"')
    code=code.replace('#include "../scriptarray/scriptarray.h"',f'#include "{unit.parent.parent}/scriptarray/scriptarray.h"')
    name.with_suffix(".cpp").write_text(code)
    compare("dictionary",{"dictionary":[dictionary.SOURCE[7:-4]]},modules=["host_abi"],
            sources=["host_abi",str(name)],sanitize="--sanitize" in sys.argv)
