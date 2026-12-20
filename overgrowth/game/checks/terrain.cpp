// The only consumer of the original FQMS code in this project.
#include <cassert>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>
#include <Utility/fqms_simplify.hpp>
using Position=std::array<float,3>;
using Reduced=std::array<double,3>;
using Face=std::array<uint32_t,3>;
extern "C" void reduce(const Position*,size_t,const Face*,size_t,int,Reduced*,Face*,size_t*);

static std::string bytes(const char* file){
    std::ifstream in(file,std::ios::binary);
    assert(in.good());
    return {std::istreambuf_iterator<char>(in),std::istreambuf_iterator<char>()};
}
static uint32_t seed=0xc2e9fa34;
static uint32_t sample(){
    seed=seed*1664525+1013904223;
    return seed;
}
static size_t input=0, output=0;
static void compare(int example, int side, int style, int target) {
    std::vector<Position> points;
    std::vector<Face> faces;
    for(int z=0;z<side;++z) for(int x=0;x<side;++x){
        float y=0;
        switch(style%6){
            case 1: y=x<side/2 ? 5 : 7; break;
            case 2: y=float(int(sample()%4096)-2048)/256; break;
            case 3: y=float(x*x-z*z)/2048; break;
            case 4: y=float(x-z)/32; break;
            case 5: y=float(int(sample()%10)-5)/256; break;
        }
        points.push_back({float(x)-side*0.5f,y,float(z)-side*0.25f});
    }
    for(int z=0;z<side-1;++z) for(int x=0;x<side-1;++x){
        if (style>=6 && (x==side/2 || sample()%13==0)) continue;
        uint32_t a=x+z*side,b=a+1,c=a+side,d=c+1;
        if(style%2 && sample()%2){
            faces.push_back({a,c,b});
            faces.push_back({b,c,d});
        } else {
            faces.push_back({a,c,d});
            faces.push_back({a,d,b});
        }
    }
    assert(!faces.empty());
    Simplify::vertices.clear();
    Simplify::triangles.clear();
    for (auto p:points){
        Simplify::Vertex v{};
        v.p=vec3f(p[0],p[1],p[2]);
        Simplify::vertices.push_back(v);
    }
    for(auto f:faces){
        Simplify::Triangle t{};
        for(int i=0;i<3;++i) t.v[i]=int(f[i]);
        t.material=-1;
        Simplify::triangles.push_back(t);
    }
    Simplify::simplify_mesh(target);
    Simplify::write_obj("original.obj");
    std::vector<Reduced> out(points.size());
    std::vector<Face> idx(faces.size());
    size_t sizes[2];
    reduce(points.data(),points.size(),faces.data(),faces.size(),target,out.data(),idx.data(),sizes);
    if(sizes[0]!=Simplify::vertices.size() || sizes[1]!=Simplify::triangles.size()){
        fprintf(stderr,"Terrain %d style %d n %d goal %d. Vertices %zu/%zu faces %zu/%zu\n",example,style,side,target,sizes[0],Simplify::vertices.size(),sizes[1],Simplify::triangles.size());
        std::abort();
    }
    for(size_t i=0;i<sizes[0];++i){
        auto &v=Simplify::vertices[i].p;
        Reduced orig={v.x,v.y,v.z};
        if(memcmp(orig.data(),out[i].data(),sizeof(orig))){
            fprintf(stderr,"Terrain %d. Different point %zu\n",example,i);
            std::abort();
        }
    }
    for(size_t i=0;i<sizes[1];++i)
        for(int j=0;j<3;++j)
            assert(idx[i][j]==uint32_t(Simplify::triangles[i].v[j]));
    assert(bytes("original.obj")==bytes("port.obj"));
    input+=faces.size();
    output+=sizes[1];
}
int main(){
    for(int i=0;i<192;++i){
        int side=6+sample()%39;
        int target=sample()%(2*side*side);
        if (i%7==0) target=0;
        if (i%13==0) target=side*side*3;
        compare(i,side,i%12,target);
    }
    compare(192,257,5,70000);
    printf("193 terrains matched (%zu input, %zu output faces), full precision and OBJ bytes.\n",input,output);
}
