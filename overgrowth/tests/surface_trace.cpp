#include <Graphics/modelsurfacewalker.h>
#include <vector>
#include <random>
#include <cstdio>
#ifdef LICH_COMPARE_SURFACE
extern "C" void trace_attach(ModelSurfaceWalker*, const void*, const void*);
extern "C" void trace_init(SurfaceWalker*);
extern "C" SWresults trace_move(ModelSurfaceWalker*, SurfaceWalker*, vec3*, const vec3*, float, void*);
SurfaceWalker::SurfaceWalker() { trace_init(this); }
void ModelSurfaceWalker::AttachTo(const std::vector<float>& vertices, const std::vector<unsigned>& faces) {
    trace_attach(this, &vertices, &faces);
}
SWresults ModelSurfaceWalker::Move(SurfaceWalker& sw, vec3* points, const vec3& dir, float distance,
                                     std::vector<WalkLine>* trace) {
    return trace_move(this, &sw, points, &dir, distance, trace);
}
#endif
template<class T>void emit(const T& v){std::fwrite(&v,sizeof(v),1,stdout);}
int main(){
    std::mt19937 gen(3202);
    auto number=[&](){return (int(gen()%20001)-10000)*.0002f;};
    for(int mesh=0;mesh<256;mesh++){
        ModelSurfaceWalker walker;
        std::vector<float> xyz;
        std::vector<unsigned> faces;
        for(unsigned i=0;i<81;++i){xyz.push_back(float(i%9));xyz.push_back(float(i/9));xyz.push_back(number());}
        for(unsigned i=0;i<72;++i)if(i%9<8){
            faces.insert(faces.end(),{i,i+1,i+9,i+9,i+1,i+10});
        }
        walker.AttachTo(xyz,faces);
        for(auto& info:walker.tri_info){
            emit(info.neighbors);emit(info.edge_length);
            for(int j=0;j<3;j++)if(info.neighbors[j]>=0)emit(info.edge_swapped[j]);
        }
        for(int i=0;i<256;i++){
            SurfaceWalker s;
            s.last_tri=-1; s.tri=gen()%walker.tri_info.size();s.on_edge=i%4-1;
            s.pos=vec3(.25f,.35f,.4f);
            vec3 dir(number(),number(),number());
            std::vector<WalkLine> trace;
            for(int step=0;step<3;step++){
                vec3 points[3];
                for(int j=0;j<3;++j)for(int k=0;k<3;++k)points[j][k]=xyz[faces[s.tri*3+j]*3+k];
                auto result=walker.Move(s,points,dir,0.01f+std::abs(number()),&trace);
                emit(result);emit(s.last_tri);emit(s.on_edge);emit(s.tri);emit(s.pos);
            }
            emit(trace.size());for(auto& t:trace)emit(t);
        }
    }
}
