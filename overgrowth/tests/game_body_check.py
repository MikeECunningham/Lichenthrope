"""Exercise game rigid-body setup against exact Overdone formulas without a client."""
import argparse
from hashlib import sha256
from pathlib import Path
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import BUILD, HERE, PROJECT, ROOT
from test_libm import physics_dependencies

OUT = PROJECT / "target" / "game-body-check"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Reuse a compiled libm .rlib")
    args = parser.parse_args()
    libm, dependencies = physics_dependencies()
    if args.libm:
        libm = args.libm.resolve()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / "Source/Physics/bulletworld.cpp").read_text()

    def excerpt(after, start, end):
        i = source.index(start, source.index(after))
        return source[i:source.index(end, i)]

    fragment = excerpt("mat4 GetBoneMat(", "mat4 GetBoneMat(", "BulletObject *BulletWorld::CreateCapsule")
    fragment = fragment.replace("BulletWorld::GetCapsuleTransform", "GetCapsuleTransform")
    fragment += excerpt("void CenterAtCOMTri", "void CenterAtCOMTri", "\n}\n") + "\n}\n"
    fragment += "void filters(float mass, BWFlags flags, short& collision_group, short& collision_flags) {\n"
    fragment += excerpt("short &collision_flags = object->collision_flags;", "if (mass", "dynamics_world_->addRigidBody") + "}\n"
    fragment += "void capsule(vec3 start,vec3 end,float radius,BoneCapsule& out) {\n"
    fragment += excerpt("BulletWorld::CreateCapsule(", "vec3 average", "SharedShapePtr shape")
    fragment += excerpt("BulletWorld::CreateCapsule(", "vec3 dir =", "vec3 transformed_offset")
    fragment += """out.transform=transform;out.center=average;
    for(int i=0;i<2;++i){out.points[i]=positions[i];out.radii[i]=radii[i];}
}
btTransform slide(const vec3& from,const vec3& to,const vec3& pos,const btTransform& body){
"""
    fragment += excerpt("BulletWorld::CreateSpikeConstraint(", "vec3 axis =", "btRigidBody *pBodyB")
    fragment += "return body.inverse() * frameInW;\n}\n"
    # Pin the exact operations compiled below. The full contact adapter
    # also depends on unrelated world allocation and mesh caching code.
    if sha256(fragment.encode()).hexdigest() != "9e15cd57d0db01e412f7ab135334ba014dff07f4b2e6de0f21d19e03267001da":
        raise RuntimeError("Bullet body formulas changed. Review the corresponding Rust setup functions.")
    (OUT / "formulas.inc").write_text(fragment)
    declarations = (HERE / "native/game_bodies.inc").read_text()
    (OUT / "layout.inc").write_text(declarations[declarations.index("struct BodySettings"):declarations.index("static_assert")])
    compiler = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    flags = [compiler, "-std=c++17", "-I", ROOT / "Source", "-I", ROOT / "Projects/bullet3-2.89/src",
             "-iquote", OUT, "-O2", "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections", "-fdata-sections"]
    sources = [HERE / "tests/game_body_check.cpp",
               *(ROOT / "Source/Math" / f"{name}.cpp" for name in ("quaternions", "vec3math", "mat3", "mat4"))]
    for path in sources:
        subprocess.run([*flags, "-c", path, "-o", OUT / path.with_suffix(".o").name], check=True)
    subprocess.run(["rustc", "--edition=2024", "-O", "-C", "panic=abort", "--extern", f"libm={libm}",
                    *dependencies, "--crate-type=staticlib", HERE / "physics/lib.rs", "-o", OUT / "libcheck.a"], check=True)
    subprocess.run([compiler, "-Wl,--gc-sections",
                    *(OUT / path.with_suffix(".o").name for path in sources),
                    OUT / "libcheck.a", "-ldl", "-lpthread", "-o", OUT / "check"], check=True)
    subprocess.run([OUT / "check"], check=True)


if __name__ == "__main__":
    main()
