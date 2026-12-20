"""Keep scene queries in Overdone and run placement policy in Rust."""
from hashlib import sha256
from pathlib import Path

HEADER = '''static_assert(sizeof(vec3)==12 && sizeof(Field)==20 && offsetof(Field, contested)==18);
extern "C" float lich_horizontal(const vec3&, const vec3&);
extern "C" float lich_spawn_score(const vec3&,const vec3&,const Field*,size_t);
extern "C" void lich_contested(Field*,size_t);
inline float HorizontalDistance(const vec3& a,const vec3& b){return lich_horizontal(a,b);}
inline float Score(const vec3& p,const vec3& ref,const std::vector<Field>& fields){
    return lich_spawn_score(p,ref,fields.data(),fields.size());
}
inline void MarkContestedSquadSpawns(std::vector<Field>& f){lich_contested(f.data(),f.size());}
} // namespace CompetitiveSpawn
'''


def header(source, root):
    path = root / "Source/Online/competitive_spawn.h"
    print(f"cargo:rerun-if-changed={path}")
    text = path.read_text()
    if sha256(text.encode()).hexdigest() != "163d8d151923663eb63fe54afb9b5eae7bbf4467e165fff65ec493ecddba3964":
        raise ValueError("Review the competitive influence fields")
    pre = text[:text.index("inline float HorizontalDistance")].replace("#pragma once", "")
    return source.replace("#include <Online/competitive_spawn.h>", pre + HEADER)


def match(source, root):
    source = header(source, root)
    start = source.index("bool Spawn(const PlayerState& seat")
    body = source[start:source.index("    std::vector<std::pair<float, vec3>> candidates;", start)]
    body = body[:body.index("    auto near_base_height")] + body[body.index("    const float now"):]
    query = source[source.index("    auto* nav = ", start):source.index("    const size_t probes", start)]
    return source[:start] + '''
extern "C" int lich_spawn_find(const vec3&, const vec3*, size_t, size_t, const CompetitiveSpawn::Field*, size_t,
    int,int,void*,int(*)(void*,const vec3&,vec3&),int(*)(void*,const vec3&),vec3&);
''' + body + query + '''
    struct Search {
        decltype(nav) mesh;
        NavPoint& anchor;
        int id;
    } search{nav,anchor_nav,seat.object_id};
    return lich_spawn_find(origin, anchors.data(), anchors.size(), base_count, fields.data(), fields.size(),
        seat.player_id, life.searches, &search, [](void* ctx,const vec3& p,vec3& result)->int{
            return Net()->FindSafeSpot(p,vec3(0,0,1),0,&result,static_cast<Search*>(ctx)->id);
        }, [](void* ctx,const vec3& result)->int{
            auto& s=*static_cast<Search*>(ctx);
            if(!s.anchor.IsSuccess())return 1;
            auto dest=s.mesh->GetNavPoint(result);
            if(!dest.IsSuccess()||distance_squared(dest.GetPoint(),result)>=4.f)return 0;
            auto path=s.mesh->FindPath(s.anchor.GetPoint(),dest.GetPoint(),0xffff,0);
            return path.success&&!path.waypoints.empty()&&distance_squared(path.waypoints.back(),dest.GetPoint())<=4.f;
        },result);
}
''' + source[source.index("}  // namespace\nJson::Value Inspect()", start):]


def layout(source, root):
    if sha256(source.encode()).hexdigest() != '21a4bf1d11163fecd36d2bd67d1c90202184ea4825e6d6507aa59dbd4d20f807':
        raise ValueError("Review the lobby layout generator")
    source = header(source, root)
    left = source.index('std::vector<vec3> PickupSites(')
    right = source.index('}  // namespace\n\nvoid Bare(', left)
    source = source[:left] + '''
extern "C" const char* lich_map_pickup(const char*,size_t,size_t);
extern "C" size_t lich_pickup_sites(const vec3&,const vec3&,const vec3&,const vec3*,size_t,void*,
    int(*)(void*,const vec3&,const vec3&,vec3&,vec3&),int(*)(void*,const vec3&),int(*)(void*,const vec3&),vec3*);
std::vector<vec3> PickupSites(SceneGraph& graph){
    const auto entry=Entry(graph);
    vec3 mid,extent;
    auto edge=CompetitiveSpawn::Perimeter(&graph,entry,mid,extent);
    struct Scene {SceneGraph& graph; NavPoint anchor;};
    Scene scene{graph,NavPoint()};
    if(!edge.empty())scene.anchor=graph.GetNavMesh()->GetNavPoint(entry);
    vec3 points[5];
    auto count=lich_pickup_sites(entry,mid,extent,edge.data(),edge.size(),&scene,
        [](void* ctx,const vec3& a,const vec3& b,vec3& hit,vec3& normal)->int{
            return static_cast<Scene*>(ctx)->graph.bullet_world_->CheckRayCollision(a,b,&hit,&normal)!=nullptr;
        },[](void* ctx,const vec3& hit)->int{
            auto point=static_cast<Scene*>(ctx)->graph.GetNavMesh()->GetNavPoint(hit);
            return point.IsSuccess()&&distance_squared(point.GetPoint(),hit)<=1.f;
        },[](void* ctx,const vec3& p)->int{
            auto& s=*static_cast<Scene*>(ctx);
            if(!s.anchor.IsSuccess())return 1;
            const auto route=s.graph.GetNavMesh()->FindPath(s.anchor.GetPoint(),p,0xffff,0);
            return route.success&&!route.waypoints.empty()&&distance_squared(route.waypoints.back(),p)<=4.f;
        },points);
    return std::vector<vec3>(points,points+count);
}
''' + source[right:]
    return source[:source.index('    unsigned seed = ')] + '''
    for(size_t i=0;i<positions.size();++i){
        const char* id=lich_map_pickup(graph.level_name_.data(),graph.level_name_.size(),i);
''' + source[source.index('        const auto* category = '):]
