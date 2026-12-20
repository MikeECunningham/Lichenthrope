#include <cstddef>
static_assert(sizeof(mat4)==64 && alignof(mat4)==alignof(float) &&
              sizeof(vec4)==16 && sizeof(vec3)==12 && offsetof(mat4,entries)==0 &&
              offsetof(vec4,entries)==0 && offsetof(vec3,entries)==0, "Review matrix.rs layout");

extern "C" {
void lich_m4_diagonal(float*,float);
void lich_m4_read(float*,const float*,int,bool);
void lich_m4_write(float*,int,bool,const float*,std::size_t);
float lich_m4_det(const float*);
void lich_m4_add(float*,const float*,const float*);
void lich_m4_sub(float*,const float*,const float*);
void lich_m4_mul(float*,const float*,const float*);
void lich_m4_product(float*,const float*,float);
void lich_m4_div(float*,const float*,float);
void lich_m4_neg(float*,const float*);
bool lich_m4_equal(const float*,const float*);
bool lich_m4_less(const float*,const float*);
void lich_m4_point(float*,const float*,const float*);
void lich_m4_rotate(float*,const float*,const float*,bool);
void lich_m4_translate(float*,const float*,const float*,bool);
void lich_m4_transpose(float*,const float*);
void lich_m4_affine(float*,const float*,bool);
void lich_m4_inverse_transpose(float*,const float*);
void lich_m4_scale(float*,const float*);
void lich_m4_axis(float*,double,const float*,bool);
void lich_m4_simple(float*,float,unsigned);
void lich_m4_euler(float*,double,double,double,bool);
void lich_m4_rotation(float*,const float*);
void lich_m4_perspective(float*,float,float,float,float,bool);
void lich_m4_ortho(float*,float,float,float,float,float,float);
void lich_m4_normalize(float*);
void lich_m4_orthogonal(float*,bool);
void lich_m4_look(float*,const float*,const float*,const float*);
void lich_m4_add_rotation(float*,const float*);
void lich_m4_axis_angle(float*,const float*);
}

mat4::mat4(float k) { lich_m4_diagonal(entries,k); }
void mat4::LoadIdentity() { lich_m4_diagonal(entries,1.f); }
float mat4::GetDeterminant() { return lich_m4_det(entries); }
vec4 mat4::GetRow(int p) const {
    vec4 r;
    lich_m4_read(r.entries,entries,p,true);
    return r;
}
vec4 mat4::GetColumn(int p) const {
    vec4 r;
    lich_m4_read(r.entries,entries,p,false);
    return r;
}
vec3 mat4::GetRowVec3(int p) const { return GetRow(p).xyz(); }
vec3 mat4::GetColumnVec3(int p) const { return GetColumn(p).xyz(); }
void mat4::SetRow(int p,const vec4& v) { lich_m4_write(entries,p,true,v.entries,4); }
void mat4::SetRow(int p,const vec3& v) { lich_m4_write(entries,p,true,v.entries,3); }
void mat4::SetColumn(int p,const vec4& v) { lich_m4_write(entries,p,false,v.entries,4); }
void mat4::SetColumn(int p,const vec3& v) { lich_m4_write(entries,p,false,v.entries,3); }
void mat4::ToVec4(vec4* a,vec4* b,vec4* c,vec4* d) const {
    *a=GetRow(0); *b=GetRow(1); *c=GetRow(2); *d=GetRow(3);
}
void mat4::FromVec4(const vec4& a,const vec4& b,const vec4& c,const vec4& d) {
    SetRow(0,a); SetRow(1,b); SetRow(2,c); SetRow(3,d);
}

mat4 mat4::operator+(const mat4& b) const {
    float out[16];
    lich_m4_add(out,entries,b.entries);
    return mat4(out);
}
mat4 mat4::operator-(const mat4& b) const {
    float out[16];
    lich_m4_sub(out,entries,b.entries);
    return mat4(out);
}
mat4 mat4::operator*(const mat4& b) const {
    float out[16];
    lich_m4_mul(out,entries,b.entries);
    return mat4(out);
}
mat4 mat4::operator*(float k) const {
    float out[16];
    lich_m4_product(out,entries,k);
    return mat4(out);
}
mat4 mat4::operator/(float k) const {
    float out[16];
    lich_m4_div(out,entries,k);
    return mat4(out);
}
mat4 mat4::operator-() const {
    float out[16];
    lich_m4_neg(out,entries);
    return mat4(out);
}
mat4 operator*(float k,const mat4& b) { return b*k; }
void mat4::operator+=(const mat4& b) { *this=*this+b; }
void mat4::operator-=(const mat4& b) { *this=*this-b; }
void mat4::operator*=(const mat4& b) { *this=*this*b; }
void mat4::operator*=(float k) { *this=*this*k; }
void mat4::operator/=(float k) { *this=*this/k; }
bool mat4::operator==(const mat4& b) const { return lich_m4_equal(entries,b.entries); }
bool mat4::operator!=(const mat4& b) const { return !(*this==b); }
bool operator<(const mat4& a,const mat4& b) { return lich_m4_less(a.entries,b.entries); }

vec4 mat4::operator*(const vec4& v) const {
    vec4 r;
    lich_m4_point(r.entries,entries,v.entries);
    return r;
}
vec3 mat4::operator*(const vec3& v) const { return (*this*vec4(v,1.f)).xyz(); }
vec3 mat4::GetRotatedvec3(const vec3& v) const {
    vec3 r;
    lich_m4_rotate(r.entries,entries,v.entries,false);
    return r;
}
vec3 mat4::GetInverseRotatedvec3(const vec3& v) const {
    vec3 r;
    lich_m4_rotate(r.entries,entries,v.entries,true);
    return r;
}
vec3 mat4::GetTranslatedvec3(const vec3& v) const {
    vec3 r;
    lich_m4_translate(r.entries,entries,v.entries,false);
    return r;
}
vec3 mat4::GetInverseTranslatedvec3(const vec3& v) const {
    vec3 r;
    lich_m4_translate(r.entries,entries,v.entries,true);
    return r;
}

mat4 transpose(const mat4& a) {
    float out[16];
    lich_m4_transpose(out,a.entries);
    return mat4(out);
}
mat4 invert(const mat4& a) { return transpose(a.GetInverseTranspose()); }
mat4 mat4::GetInverseTranspose() const {
    float out[16];
    lich_m4_inverse_transpose(out,entries);
    return mat4(out);
}
mat4 mat4::GetAffineInverse() const {
    float out[16];
    lich_m4_affine(out,entries,false);
    return mat4(out);
}
mat4 mat4::GetAffineInverseTranspose() const {
    float out[16];
    lich_m4_affine(out,entries,true);
    return mat4(out);
}
void mat4::InvertTranspose() { *this=GetInverseTranspose(); }
void mat4::AffineInvert() { *this=GetAffineInverse(); }
void mat4::AffineInvertTranspose() { *this=GetAffineInverseTranspose(); }

void mat4::SetScale(const vec3& v) { lich_m4_scale(entries,v.entries); }
void mat4::SetUniformScale(float k) { SetScale(vec3(k)); }
void mat4::SetTranslationPart(const vec3& v) { SetColumn(3,v); }
vec3 mat4::GetTranslationPart() const { return GetColumnVec3(3); }
void mat4::SetTranslation(const vec3& v) { LoadIdentity(); SetTranslationPart(v); }
void mat4::AddTranslation(const vec3& v) { SetTranslationPart(GetTranslatedvec3(v)); }
void mat4::SetRotationAxisDeg(double a,const vec3& v) { lich_m4_axis(entries,a,v.entries,true); }
void mat4::SetRotationAxisRad(double a,const vec3& v) { lich_m4_axis(entries,a,v.entries,false); }
void mat4::SetRotationX(float a) { lich_m4_simple(entries,a,0); }
void mat4::SetRotationY(float a) { lich_m4_simple(entries,a,1); }
void mat4::SetRotationZ(float a) { lich_m4_simple(entries,a,2); }
void mat4::SetRotationEuler(double x,double y,double z) { lich_m4_euler(entries,x,y,z,false); }
void mat4::SetRotationPartEuler(double x,double y,double z) { lich_m4_euler(entries,x,y,z,true); }
void mat4::SetRotationPart(mat4 a) { lich_m4_rotation(entries,a.entries); }
mat4 mat4::GetRotationPart() const {
    mat4 out;
    lich_m4_rotation(out.entries,entries);
    return out;
}
void mat4::SetPerspective(float y,float a,float n,float f) {
    lich_m4_perspective(entries,y,a,n,f,false);
}
void mat4::SetPerspectiveInfinite(float y,float a,float n,float f) {
    lich_m4_perspective(entries,y,a,n,f,true);
}
void mat4::SetOrtho(float l,float r,float b,float t,float n,float f) {
    lich_m4_ortho(entries,l,r,b,t,n,f);
}
void mat4::NormalizeBases() { lich_m4_normalize(entries); }
void mat4::OrthoNormalizeBases() { lich_m4_orthogonal(entries,false); }
mat4 orthonormalize(const mat4& a) {
    mat4 out(a);
    lich_m4_orthogonal(out.entries,true);
    return out;
}
void mat4::SetLookAt(const vec3& a,const vec3& b,const vec3& up) {
    lich_m4_look(entries,a.entries,b.entries,up.entries);
}
void mat4::AddRotation(const vec3& v) { lich_m4_add_rotation(entries,v.entries); }
vec4 AxisAngleFromMat4(const mat4& m) {
    vec4 r;
    lich_m4_axis_angle(r.entries,m.entries);
    return r;
}
