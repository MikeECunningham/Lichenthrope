// Exercise the public mat3/mat4 C++ ABI once against each implementation.
#include <Math/mat3.h>
#include <cmath>
#include <cstdio>

namespace {
unsigned state=0x90891123u;
float sample() {
    state=state*1664525u+1013904223u;
    return static_cast<float>(state>>8)/2097152.f-4.f;
}
template<class T> void emit(const T& x) {
    std::fwrite(x.entries,1,sizeof(x.entries),stdout);
}
void emit(float x) { std::fwrite(&x,sizeof(float),1,stdout); }
}

int main() {
    for (int test=0;test<2048;++test) {
        mat4 a,b;
        for (float& x:a.entries) x=sample();
        for (float& x:b.entries) x=sample();
        if (test&1) a.SetRow(3,vec4(0,0,-0.f,1));
        if (test&2) b.SetRow(3,vec4(0,0,0,1));
        if (test%17==0) a.SetRow(1,a.GetRow(0));
        if (test%31==0) a=mat4(0.f);
        if (test%37==0) a=mat4();
        vec3 v=b.GetColumnVec3(0),u=b.GetColumnVec3(1);
        if (test%47==0) v=vec3();
        float k=test%5==0 ? 0.f : test%5==1 ? 1.f : sample();
        emit(mat3(a)); emit(mat3(k)); emit(mat3(a)*v);
        emit(mat4(k)); emit(a.GetDeterminant());
        emit(a*b); emit(a+b); emit(a-b); emit(k*a); emit(a/k); emit(-a);
        emit(float(a==b)); emit(float(a!=a)); emit(float(a<b));
        emit(a*v); emit(a*b.GetRow(0)); emit(a.GetRotatedvec3(v));
        emit(a.GetInverseRotatedvec3(v)); emit(a.GetTranslatedvec3(v));
        emit(a.GetInverseTranslatedvec3(v));
        emit(transpose(a)); emit(invert(a)); emit(a.GetInverseTranspose());
        emit(a.GetAffineInverse()); emit(a.GetAffineInverseTranspose());
        mat4 m=a;
        m*=m; emit(m); m+=m; emit(m); m-=a; emit(m); m/=k; emit(m);
        m*=k; emit(m);
        m=a; m.InvertTranspose(); emit(m);
        m=a; m.AffineInvertTranspose(); emit(m);
        m=a; m.AffineInvert(); emit(m);
        for (int j=-1;j<=4;++j) {
            emit(a.GetRow(j)); emit(a.GetColumn(j));
            emit(a.GetRowVec3(j)); emit(a.GetColumnVec3(j));
        }
        vec4 r0,r1,r2,r3;
        a.ToVec4(&r0,&r1,&r2,&r3);
        m.FromVec4(r3,r1,r0,r2); emit(m);
        m.SetColumn(2,r0); m.SetRow(0,u); m.SetColumn(1,v); emit(m);
        m.SetScale(v); emit(m); m.SetUniformScale(k); emit(m);
        m.SetTranslation(v); emit(m); m.AddTranslation(u); emit(m.GetTranslationPart());
        m.SetRotationPart(b); emit(m); emit(m.GetRotationPart());
        m=a; m.OrthoNormalizeBases(); emit(m); emit(orthonormalize(a));
        m=a; m.NormalizeBases(); emit(m);
        m.SetLookAt(v,u,b.GetColumnVec3(2)); emit(m);
        const double theta=(test%19==0 ? 180.0 : double(u[0])*93.333);
        m.SetRotationAxisDeg(theta,v); emit(m); emit(AxisAngleFromMat4(m));
        m.SetRotationAxisRad(theta,v); emit(m);
        m.SetRotationEuler(theta,theta+v[2],-theta); emit(m);
        m=a; m.SetRotationPartEuler(theta,v[0],u[0]); emit(m);
        m.SetRotationX(k); emit(m);
        m.SetRotationY(k); emit(m);
        m.SetRotationZ(k); emit(m);
        m=a; m.AddRotation(v); emit(m);
        m.SetPerspective(75.f+u[0],1.7f,.02f,123.f); emit(m);
        m.SetPerspectiveInfinite(75.f+u[0],1.7f,.02f,123.f); emit(m);
        m.SetOrtho(-6,u[0],-7,u[1],.01f,300.f); emit(m);
    }
}
