// Preserve every caller's C++ signature and stored slot index.
#ifndef LICH_ARMOR_API
#define LICH_ARMOR_API
#include <array>
#include <string>
class Object;
namespace ArmorProtection {
void ApplyMaterial(Object&,int);
enum Material {Wood=1, Chitin=2, Dog=3, Grey=4, Leather=Wood, Reinforced=Chitin, Metal=Dog};
using Coverage=std::array<int,9>;
extern "C" {
bool lich_armor_guard(unsigned);
int lich_material_next(unsigned,int);
int lich_material_restore(unsigned,int,bool);
const char* lich_material_name(int);
int lich_material(const char*,size_t,int);
float lich_armor_rating(const int*);
}
inline bool HasWoodenGuard(unsigned i){return lich_armor_guard(i);}
inline int NextShopMaterial(unsigned i,int m){return lich_material_next(i,m);}
inline int RestoredShopMaterial(unsigned i,int m,bool legacy=true){return lich_material_restore(i,m,legacy);}
inline const char* MaterialName(int m){return lich_material_name(m);}
inline float Rating(const Coverage& row){return lich_armor_rating(row.data());}
inline int MaterialTier(const std::string& name,int fallback=Dog){return lich_material(name.data(),name.size(),fallback);}
}
#endif
