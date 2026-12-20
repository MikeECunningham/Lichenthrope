// Compare both entry-point implementations with byte-identical inputs.
#include <Math/quaternions.h>
#include <Graphics/bonetransform.h>
#include <cstdio>
#include <random>

void QuaternionNormalize(quaternion*);
quaternion QuaternionMultiply(const quaternion*, const quaternion*);
void QuaternionMultiply(const quaternion*, const quaternion*, quaternion*);
void QuaternionMultiply(const vec3*, const quaternion*, quaternion*);
void QuaternionMultiplyVector(quaternion*, quaternion*, vec3*);
void QuaternionMultiplyVector(quaternion*, quaternion*, quaternion*, vec3*);
void QuaternionRotate(quaternion*, vec3, float);
quaternion QuatScale(quaternion, float);

static void emit(float value) {
    fwrite(&value, sizeof(value), 1, stdout);
}
template <class T> static void emit(const T& value) {
    for (float f : value.entries)
        emit(f);
}

static void emit(const BoneTransform& pose) {
    emit(pose.rotation);
    emit(pose.origin);
}

int main() {
    std::mt19937 rng(0x44d);
    auto f = [&]() { return (int(rng() % 200001) - 100000) * 0.00002f; };
    auto quat = [&]() {
        const float x = f(), y = f(), z = f(), w = f();
        return quaternion(x, y, z, w);
    };
    for (int i = 0; i < 4096; ++i) {
        auto a = quat(), b = quat();
        const float x = f(), y = f(), z = f(), angle = f() * 3.14f, t = f();
        const vec3 p(x, y, z);
        if (i == 0)
            a = quaternion();
        if (i == 1)
            a = quaternion(0, 0, 0, -1);
        if (i == 2)
            a = quaternion(1, 0, 0, 0);
        if (i == 3)
            a = quaternion(0, 1, 0, 0);
        if (i == 4)
            a = quaternion(0, 0, 1, 0);
        if (i == 5)
            a = quaternion(0.0001f, 0, 0, 1);
        if (i == 6)
            a = quaternion(0, 1, 0, 1);
        if (i == 7)
            b = a;
        if (i == 8)
            b = a * -1.0f;
        if (i == 9)
            a = quaternion(0, 0, 0, 0);
        auto normalized = normalize(a);
        emit(normalized);
        quaternion q = a;
        QuaternionNormalize(&q);
        emit(q);
        emit(QNormalize(a));
        emit(Length2(a));
        emit(Quat_Mult(a, b));
        emit(QuaternionMultiply(&a, &b));
        QuaternionMultiply(&a, &b, &q);
        emit(q);
        QuaternionMultiply(&p, &b, &q);
        emit(q);
        emit(a * b);
        emit(a * p);
        emit(ASMult(a, p));
        emit(a * t);
        emit(a + b);
        q = a;
        q += b;
        emit(q);
        emit(dot(a, b));
        emit(float(a == b));
        emit(float(a != b));
        emit(Quat2Vector(a));
        emit(invert(a));
        emit(invert_by_val(a));
        auto inverse = a;
        QuaternionInvert(&inverse);
        emit(inverse);
        vec3 v = p;
        QuaternionMultiplyVector(&a, &v);
        emit(v);
        v = p;
        QuaternionMultiplyVector(&a, &inverse, &v);
        emit(v);
        v = p;
        QuaternionMultiplyVector(&a, &inverse, &q, &v);
        emit(v);
        emit(q);
        emit(QuaternionFromAxisAngle(p, angle));
        emit(quaternion(vec4(p, angle)));
        emit(Quat_2_AA(normalized));
        float rotation;
        QuaternionToAxisAngle(a, &v, &rotation);
        emit(v);
        emit(rotation);
        q = a;
        QuaternionRotate(&q, p, angle);
        emit(q);
        emit(QuaternionToEuler(a));
        emit(quaternion(false, p));
        emit(quaternion(true, p * 180.0f));
        emit(EulerToQuaternion(p));
        emit(Slerp(a, b, t));
        emit(Slerp(normalized, normalize(b), t));
        emit(QuatScale(a, t));
        emit(Mat3FromQuaternion(a));
        const auto m = Mat4FromQuaternion(a);
        emit(m);
        emit(QuaternionFromMat4(m));

        BoneTransform left;
        emit(left);
        left.origin = p;
        left.rotation = a;
        BoneTransform right;
        right.rotation = b;
        right.origin = vec3(y, z, x);
        const mat4 affine = left.GetMat4();
        emit(affine);
        emit(BoneTransform(affine));
        BoneTransform assigned;
        emit(assigned = affine);
        emit(invert(left));
        emit(left * right);
        emit(a * right);
        emit(left * p);
        emit(mix(left, right, t));
        emit(ApplyParentRotations({right, left, right}, 0, {2, -1, 1}));
        emit(float(left == right));
        emit(float(left == left));
        assigned.LoadIdentity();
        emit(assigned);
    }
}
