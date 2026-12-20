// Math and policy comparison for Source/Physics/bulletworld.cpp.
#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <LinearMath/btTransform.h>
#include <BulletCollision/BroadphaseCollision/btBroadphaseProxy.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <vector>
#include "layout.inc"
struct Model {
    std::vector<float> vertices;
    std::vector<unsigned> faces;
    vec3 old_center;
};
using BWFlags=unsigned char;
enum { BW_NO_STATIC_COLLISIONS=1,BW_NO_DYNAMIC_COLLISIONS=2,BW_DECALS_ONLY=16,BW_ABSTRACT_ITEM=32,DecalsOnlyFilter=64 };
#include "formulas.inc"
extern "C" {
void lich_game_from_gl(const float*,const btVector3*,btTransform*);
void lich_game_to_gl(const btTransform*,float*);
void lich_game_from_quat(const float*,const btVector3*,btTransform*);
void lich_bt_orientation(const btMatrix3x3*,float*);
void lich_game_restore_inertia(const btVector3*,btVector3*);
int lich_game_awake(int);
bool lich_game_body(float,BWFlags,BodySettings*);
void lich_game_bone_matrix(const float*,const float*,float*);
void lich_game_capsule(const float*,const float*,float,BoneCapsule*);
void lich_game_slide_joint(const btTransform*,const float*,const float*,const float*,SlideJoint*);
size_t lich_game_center_hull(float*,size_t,const unsigned*,size_t,float*);
void lich_game_static_entry(const float*,const float*,size_t,const unsigned*,size_t,unsigned,float*,int*);
}

static int iteration;
static void same(const float* expected,const float* actual,int n,const char* field) {
    for(int i=0;i<n;++i) if (std::memcmp(expected+i,actual+i,sizeof(float))!=0) {
        std::fprintf(stderr,"%s at %d [%d] got %a expected %a\n",field,iteration,i,actual[i],expected[i]);
        std::abort();
    }
}
int main(){
    std::mt19937 rng(7);
    auto sample=[&](){return (static_cast<int>(rng()%200000)-100000)*.00173f;};
    for (iteration=0;iteration<8192;++iteration) {
        BWFlags flags=static_cast<BWFlags>(iteration);
        float mass=iteration&256?0.f:2.5f;
        BodySettings body;
        short group,mask;
        filters(mass,flags,group,mask);
        if(lich_game_body(mass,flags,&body)!=(mass!=0.f) || body.group!=group || body.mask!=mask ||
           body.friction!=1.f || body.restitution!=.4f || body.sleepLinear!=2.4f || body.sleepAngular!=3.f) std::abort();
        vec3 a(sample(),sample(),sample()),b(sample(),sample(),sample()),p(sample(),sample(),sample());
        if (iteration%13==0) b=a+vec3(0,0,1);
        if (iteration%17==0) b=a;
        mat4 m;
        lich_game_bone_matrix(a.entries,b.entries,m.entries);
        same(GetBoneMat(a,b).entries,m.entries,16,"bone");
        same(GetCapsuleTransform(a,b).entries,m.entries,16,"capsule basis");
        {
            btTransform original,actual;
            original.setFromOpenGLMatrix(m.entries);
            lich_game_from_gl(m.entries,nullptr,&actual);
            mat4 first,second;
            original.getOpenGLMatrix(first.entries);
            lich_game_to_gl(&actual,second.entries);
            same(first.entries,second.entries,16,"OpenGL matrix");
            const btVector3 origin(a[0],a[1],a[2]);
            original.setOrigin(origin);
            lich_game_from_gl(m.entries,&origin,&actual);
            same(&original.getOrigin()[0],&actual.getOrigin()[0],3,"translation preserved");
            float q[]={sample(),sample(),sample(),sample()};
            original.setRotation(btQuaternion(q[0],q[1],q[2],q[3]));
            lich_game_from_quat(q,&origin,&actual);
            original.getOpenGLMatrix(first.entries);
            lich_game_to_gl(&actual,second.entries);
            same(first.entries,second.entries,16,"rotation from quaternion");
            const auto expect=original.getRotation();
            lich_bt_orientation(&actual.getBasis(),q);
            same(&expect[0],q,4,"rotation to quaternion");
            btVector3 inv(a[0],a[1],0.f),inertia;
            lich_game_restore_inertia(&inv,&inertia);
            for(int j=0;j<3;++j) if (inertia[j]!=1.f/inv[j]) std::abort();
            int state=iteration%6;
            if (lich_game_awake(state)!=(state==1 || state==4)) std::abort();
        }
        BoneCapsule ref,got;
        float radius=.01f*(iteration%50);
        capsule(a,b,radius,ref);
        lich_game_capsule(a.entries,b.entries,radius,&got);
        same(ref.transform.entries,got.transform.entries,16,"capsule");
        same(ref.center.entries,got.center.entries,3,"center");
        same(ref.radii,got.radii,2,"radii");
        for(int i=0;i<2;++i) same(&ref.points[i][0],&got.points[i][0],3,"points");
        if (a!=b) {
            btTransform t;
            t.setFromOpenGLMatrix(m.entries);
            auto f=slide(a,b,p,t);
            SlideJoint joint;
            lich_game_slide_joint(&t,a.entries,b.entries,p.entries,&joint);
            for(int i=0;i<3;++i) same(&f.getBasis()[i][0],&joint.frame.getBasis()[i][0],3,"joint frame");
            same(&f.getOrigin()[0],&joint.frame.getOrigin()[0],3,"pivot");
            if (joint.bounds[0][2]!=-distance(a,p) || joint.bounds[1][2]!=distance(b,p) ||
                joint.cfm!=1.f-.999f || joint.erp!=.2f*.999f || joint.force!=5.f) std::abort();
        }
        Model model;
        model.old_center=a;
        for (int i=0;i<21;++i) model.vertices.push_back(sample());
        model.faces={0,1,2,3,4,5,4,5,6,3,4,6};
        Model other=model;
        float world[21];
        int indices[12];
        lich_game_static_entry(m.entries,model.vertices.data(),7,model.faces.data(),12,iteration,world,indices);
        for(int i=0;i<7;++i) {
            const auto* v=&model.vertices[i*3];
            same((m*vec3(v[0],v[1],v[2])).entries,&world[i*3],3,"static vertex");
        }
        for(int i=0;i<12;++i) if(indices[i]!=int(model.faces[i])+iteration) std::abort();
        CenterAtCOMTri(model);
        const auto count=lich_game_center_hull(other.vertices.data(),7,other.faces.data(),12,other.old_center.entries);
        if (count*3!=model.vertices.size()) std::abort();
        same(model.old_center.entries,other.old_center.entries,3,"marker center");
        same(model.vertices.data(),other.vertices.data(),count*3,"hull");
    }
    std::puts("8,192 game body settings, frame, constraint and collision hull cases matched");
}
