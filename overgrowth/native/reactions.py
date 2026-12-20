from hashlib import sha256

SOURCE = "Source/Asset/Asset/reactions.cpp"

def patch(source):
    if sha256(source.encode()).hexdigest() != "7ddb6a902ec28f5bbea68a9a08394110e46797c3e48bd38d06181fa902c0a3ca":
        raise ValueError("Reconcile reactions with assets.rs")
    source = source.replace("int Reaction::Load(", """
extern "C" int lich_reaction(const TiXmlElement*, Reaction*, void(*)(Reaction*, const char*));
extern "C" size_t lich_reaction_choice(float, size_t);
int Reaction::Load(""")
    source = (source[:source.index("        TiXmlElement* field =")] + """
        mirrored = lich_reaction(root, this, [](Reaction* r,const char* path) {
            r->anim_paths.emplace_back(path);
        });
""" + source[source.index("    } else {\n        return kLoadErrorMissingFile;"):])
    return (source[:source.index("    float choose_val")] + """
    static const std::string empty;
    if (anim_paths.empty()) return empty;
    return anim_paths[lich_reaction_choice(severity, anim_paths.size())];
""" + source[source.index("}\n\nint Reaction::IsMirrored"):])
