"""Keep the original C++ class ABI over Rust's column-major mat3 operations."""
from hashlib import sha256

SOURCE = "Source/Math/mat3.cpp"
_EXPECTED = "ebc5e5ce007fcefe98e33710d0f7d5fa723426ed4d2517a6bebd4ebacb2cdbd7"


def patch(source):
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise ValueError("Reconcile matrix.rs with updated mat3.cpp")
    # Keep only trivial value and pointer copy constructors.
    return (source[:source.index("mat3::mat3(float val")] +
            source[source.index("mat3::mat3(float e0"):source.index("mat3::mat3(const mat4")] +
            """
#include <cstddef>
static_assert(sizeof(mat3)==36 && sizeof(mat4)==64 && sizeof(vec3)==12 &&
    offsetof(mat3,entries)==0 && alignof(mat3)==alignof(float), "Review matrix.rs layout");
extern "C" {
void lich_m3_diagonal(float*,float);
void lich_m3_from(float*,const float*);
void lich_m3_vec(float*,const float*,const float*);
}
mat3::mat3(float val) { lich_m3_diagonal(entries,val); }
mat3::mat3(const mat4& m) { lich_m3_from(entries,m.entries); }
vec3 mat3::operator*(const vec3& rhs) const {
    vec3 out;
    lich_m3_vec(out.entries,entries,rhs.entries);
    return out;
}
""")
