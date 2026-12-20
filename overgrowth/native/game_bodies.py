"""Apply only to the hash-checked BulletWorld source from contacts.py."""
from pathlib import Path


def patch_bodies(source):
    declarations, *methods = Path(__file__).with_suffix(".inc").read_text().split("// METHOD ")
    for method in methods:
        name, body = method.split("\n",1)
        signature = name + "("
        start = source.index("{", source.index(signature)) + 1
        end = source.index("\n}", start)
        source = source[:start] + "\n" + body.rstrip() + source[end:]
    insertion = source.index("BulletObject *BulletWorld::CreateRigidBody(")
    source = source[:insertion] + declarations + source[insertion:]
    start = source.index("    std::vector<std::pair",source.index("void BulletWorld::UnlinkObject("))
    end = source.index("    std::list<BulletObject", start)
    source = source[:start] + """    releaseJoints(dynamics_world_,temp_constraints_,bullet_object);
    releaseJoints(dynamics_world_,fixed_constraints_,bullet_object);
""" + source[end:]
    start = source.index("        // int start_vert_indices",source.index("void BulletWorld::FinalizeStaticEntries("))
    end = source.index("    // Create physics object",start)
    return source[:start] + """        const size_t base=vertices.size(), offset=vert_indices.size();
        vertices.resize(base+model.vertices.size());
        vert_indices.resize(offset+model.faces.size());
        lich_game_static_entry(transform.entries,model.vertices.data(),model.vertices.size()/3,
            model.faces.data(),model.faces.size(),base/3,model.vertices.empty()?nullptr:&vertices[base],
            model.faces.empty()?nullptr:&vert_indices[offset]);
    }
    if (vertices.empty() || vert_indices.empty()) return;
""" + source[end:]
