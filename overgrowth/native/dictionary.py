"""Keep the AngelScript add-on's calling conventions, registration and GC.
The dictionary backing store, values, list parsing and iterators are Rust.
"""
from pathlib import Path
from hashlib import sha256

SOURCE="Source/Scripting/angelscript/add_on/scriptdictionary/scriptdictionary.cpp"

def patch(source):
    if sha256(source.encode()).hexdigest()!="28d768b89bcb277eaf50a8b77aa33a8c2f26b2358f56ea9788081ddaa94e1b8b":
        raise ValueError("Review AngelScript dictionary ABI")
    lines=source.splitlines(keepends=True)
    def keep(start,end):
        return "".join(lines[start-1:end])
    abi=Path(__file__).with_suffix(".inc").read_text()
    # Both constructors are protected. Only the two factories allocate a
    # dictionary. Reserve a pointer-sized extension for its ordered entries.
    factories=keep(46,88).replace("asAllocMem(sizeof(CScriptDictionary))",
                                  "asAllocMem(sizeof(CScriptDictionary)+sizeof(void*))")
    factories=factories.replace("    engine = e;","    engine = e;\n    lich_dictionary_new(this);")
    return (keep(1,45)+abi+factories+"    lich_dictionary_list(this, buffer);\n}\n"
            +keep(179,210).replace("    DeleteAll();","    lich_dictionary_drop(this);")
            +keep(382,547)+keep(744,1086)+"\nEND_AS_NAMESPACE\n")
