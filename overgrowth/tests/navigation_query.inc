// The interactive editor also asks for the entered polygon, arbitrary
// output lengths, partial results and incremental search progress.
extern "C" {
dtStatus lich_query_circle(void*,dtPolyRef,const float*,float,const dtQueryFilter*,dtPolyRef*,dtPolyRef*,float*,int*,int);
dtStatus lich_query_shape(void*,dtPolyRef,const float*,int,const dtQueryFilter*,dtPolyRef*,dtPolyRef*,float*,int*,int);
dtStatus lich_query_wall(void*,dtPolyRef,const float*,float,const dtQueryFilter*,float*,float*,float*);
dtStatus lich_query_local(void*,dtPolyRef,const float*,float,const dtQueryFilter*,dtPolyRef*,dtPolyRef*,int*,int);
dtStatus lich_query_move(void*,dtPolyRef,const float*,const float*,const dtQueryFilter*,float*,dtPolyRef*,int*,int);
void* lich_query_new();
void lich_query_delete(void*);
dtStatus lich_query_init(void*,const dtNavMesh*,int);
int lich_query_capacity(const void*);
dtStatus lich_query_start(void*,dtPolyRef,dtPolyRef,const float*,const float*,const dtQueryFilter*);
dtStatus lich_query_advance(void*,int,int*);
dtStatus lich_query_finish(void*,dtPolyRef*,int*,int);
dtStatus lich_query_straight(void*,const float*,const float*,const dtPolyRef*,int,float*,unsigned char*,dtPolyRef*,int*,int);
dtStatus lich_query_endpoints(const dtNavMesh*,dtPolyRef,dtPolyRef,float*,float*);
}
struct Inspector {
    void* state;
    Inspector(const dtNavMesh* mesh,int budget):state(lich_query_new()){
        require(state && dtStatusSucceed(lich_query_init(state,mesh,budget)) &&
                lich_query_capacity(state)==budget,"inspector allocation");
    }
    ~Inspector(){lich_query_delete(state);}
    void check(NavContext& c,dtPolyRef from,dtPolyRef to,const float* start,const float* end,
               const dtPolyRef* route,int count,int test){
        dtNavMeshQuery& q=*c.query;
        dtPolyRef expected[256]{},actual[256]{};
        int n=0,m=0;
        const int limit=test%5==0 ? 3:256;
        LichPath x{},y{};
        auto ref=q.findStraightPath(start,end,route,count,x.points[0],x.flags,expected,&n,limit);
        auto rust=lich_query_straight(state,start,end,route,count,y.points[0],y.flags,actual,&m,limit);
        require(ref==rust && n==m && !std::memcmp(x.points,y.points,n*12) &&
                !std::memcmp(x.flags,y.flags,n) && !std::memcmp(expected,actual,n*4),"entry refs",test);
        for(int k=0;k<n;++k){
            if(!(x.flags[k]&DT_STRAIGHTPATH_OFFMESH_CONNECTION))continue;
            float a[6]{},b[6]{};
            for(dtPolyRef prev:{k?expected[k-1]:from,to}){
                ref=c.mesh->getOffMeshConnectionPolyEndPoints(prev,expected[k],a,a+3);
                rust=lich_query_endpoints(c.mesh,prev,actual[k],b,b+3);
                require(ref==rust && !std::memcmp(a,b,sizeof a),"jump endpoints",test);
            }
        }
        const float radius=.3f+(test%7)*.73f;
        const float verts[]={start[0]-radius,0,start[2],
            start[0],0,start[2]+radius,start[0]+radius,0,start[2],start[0],0,start[2]-radius};
        dtPolyRef xp[256]{},yp[256]{};
        float xc[256]{},yc[256]{};
        ref=q.findPolysAroundCircle(from,start,radius,&c.filter,expected,xp,xc,&n,limit);
        rust=lich_query_circle(state,from,start,radius,&c.filter,actual,yp,yc,&m,limit);
        require(ref==rust && n==m && !std::memcmp(expected,actual,n*4) &&
            !std::memcmp(xp,yp,n*4) && !std::memcmp(xc,yc,n*4),"circle",test);
        ref=q.findPolysAroundShape(from,verts,4,&c.filter,expected,xp,xc,&n,limit);
        rust=lich_query_shape(state,from,verts,4,&c.filter,actual,yp,yc,&m,limit);
        require(ref==rust && n==m && !std::memcmp(expected,actual,n*4) &&
            !std::memcmp(xp,yp,n*4) && !std::memcmp(xc,yc,n*4),"shape",test);
        float wall[7]{},hit[7]{};
        ref=q.findDistanceToWall(from,start,100,&c.filter,wall,wall+1,wall+4);
        rust=lich_query_wall(state,from,start,100,&c.filter,hit,hit+1,hit+4);
        require(ref==rust && !std::memcmp(wall,hit,sizeof wall),"wall",test);
        ref=q.findLocalNeighbourhood(from,start,radius,&c.filter,expected,xp,&n,limit);
        rust=lich_query_local(state,from,start,radius,&c.filter,actual,yp,&m,limit);
        require(ref==rust && n==m && !std::memcmp(expected,actual,n*4) &&
            !std::memcmp(xp,yp,n*4),"local",test);
        ref=q.moveAlongSurface(from,start,end,&c.filter,xc,expected,&n,limit);
        rust=lich_query_move(state,from,start,end,&c.filter,yc,actual,&m,limit);
        require(ref==rust && n==m && !std::memcmp(expected,actual,n*4) &&
            !std::memcmp(xc,yc,12),"surface",test);
        ref=q.initSlicedFindPath(from,to,start,end,&c.filter);
        rust=lich_query_start(state,from,to,start,end,&c.filter);
        require(ref==rust,"sliced start",test);
        for(int step=0;dtStatusInProgress(ref) && step<4096;++step){
            const int amount=1+(test%8);
            int a=-1,b=-1;
            ref=q.updateSlicedFindPath(amount,&a);
            rust=lich_query_advance(state,amount,&b);
            if(ref!=rust || a!=b)
                std::fprintf(stderr,"step %d expected %x %d got %x %d\n",step,ref,a,rust,b);
            require(ref==rust && a==b,"sliced progress",test);
            if(test%17==0)break;
        }
        ref=q.finalizeSlicedFindPath(expected,&n,limit);
        rust=lich_query_finish(state,actual,&m,limit);
        require(ref==rust && n==m && !std::memcmp(expected,actual,n*4),"sliced route",test);
    }
};
