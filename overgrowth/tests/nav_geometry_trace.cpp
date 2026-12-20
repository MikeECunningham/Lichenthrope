// Compare the engine's mesh importer, tile lists and one-sided ray hits.
#include <AI/input_geom.h>
#include <Recast.h>
#include <algorithm>
#include <cassert>
#include <random>
#include <cstdio>

FILE *my_fopen(const char *name, const char *mode) { return fopen(name, mode); }
template <class T> void emit(const T &value) { fwrite(&value,sizeof(value),1,stdout); }
int main() {
    std::mt19937 rng(1847);
    rcContext ctx;
    for (int k=0; k<48; ++k) {
        FILE *fp = fopen("terrain.obj","wb");
        int w = 3 + k;
        for (int z=0;z<w;z++) {
            for (int x=0;x<w;x++)
                fprintf(fp,"\tv %d %.8f %d\r\n",x,(rng()%400)*0.03,z);
        }
        fprintf(fp,"# quad tiles with shared edges\nvn 0 1 0\nvt 0.5 1\n");
        for(int z=1;z<w;z++) {
            for(int x=1;x<w;x++) {
                int a=x+(z-1)*w;
                fprintf(fp," f %d/1 %d//1 %d %d\n",a,a+w,a+w+1,a+1);
            }
        }
        fprintf(fp,"f -1 -2 -3\nf 0 2 3\nf 1 1 1\n");
        fclose(fp);
        InputGeom geom;
        assert(geom.loadMesh(&ctx,"terrain.obj"));
        auto m=geom.getMesh();
        assert(m->getTriCount()==2*(w-1)*(w-1)+2);
        fwrite(m->getVerts(),sizeof(float)*3,m->getVertCount(),stdout);
        fwrite(m->getNormals(),sizeof(float)*3,m->getTriCount(),stdout);
        for(int limit: {7,65,256}) {
            rcChunkyTriMesh mesh;
            assert(rcCreateChunkyTriMesh(m->getVerts(),m->getTris(),m->getTriCount(),limit,&mesh));
            emit(mesh.nnodes); emit(mesh.maxTrisPerChunk);
            for(int i=0;i<mesh.nnodes;i++) {
                auto &n=mesh.nodes[i];
                emit(n.bmin); emit(n.bmax); emit(n.i);
                if(n.i>=0) emit(n.n);
            }
            fwrite(mesh.tris,sizeof(int)*3,mesh.ntris,stdout);
            int ids[32];
            auto coord=[&](){return float(int(rng()%(w*14))-w*2)/10;};
            for(int i=0;i<256;i++){
                float a[]={coord(),coord()},b[]={coord(),coord()};
                if(i%8==0) b[0]=a[0];
                auto dump=[&](int n){emit(n);fwrite(ids,sizeof(int),n,stdout);};
                dump(rcGetChunksOverlappingSegment(&mesh,a,b,ids,i%33));
                float start[]={a[0],20.f,a[1]},end[]={b[0],-2.f,b[1]},t=-1.f;
                emit(geom.raycastMesh(start,end,t));emit(t);
                for(int j=0;j<2;j++) if(a[j]>b[j])std::swap(a[j],b[j]);
                dump(rcGetChunksOverlappingRect(&mesh,a,b,ids,i%33));
            }
        }
    }
}
