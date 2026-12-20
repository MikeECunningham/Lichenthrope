// Wolfire Games LLC, 2022. Apache-2.0. TinyXML borrowed views.
using Element = const TiXmlElement*;
using Attr = const TiXmlAttribute*;
struct LichAttack {
    const char* paths[9];
    int height, direction;
    bool flags[6], has_cut, has_stab;
    int cut_type, stab_type;
    float impact[3], cut[3], stab[3], ranges[4][2];
};
static_assert(sizeof(LichAttack) == 168, "assets.rs attack layout");
extern "C" {
void lich_attack(Element, LichAttack*);
Element lich_xml_child(Element e) { return e->FirstChildElement(); }
Element lich_xml_next(Element e) { return e->NextSiblingElement(); }
const char* lich_xml_key(Element e) { return e->Value(); }
const char* lich_xml_text(Element e) { return e->GetText(); }
const char* lich_xml_get(Element e, const char* k) { return e->Attribute(k); }
int lich_xml_float(Element e, const char* k, float* v) { return e->QueryFloatAttribute(k,v)==TIXML_SUCCESS; }
int lich_xml_int(Element e, const char* k, int* v) { return e->QueryIntAttribute(k,v)==TIXML_SUCCESS; }
Attr lich_xml_first_attr(Element e) { return e->FirstAttribute(); }
Attr lich_xml_next_attr(Attr a) { return a->Next(); }
const char* lich_xml_attr_key(Attr a) { return a->Name(); }
const char* lich_xml_attr_val(Attr a) { return a->Value(); }
bool lich_xml_attack_test(const char* text, LichAttack* out) {
    TiXmlDocument doc;
    doc.Parse(text);
    if (!doc.RootElement()) return false;
    lich_attack(doc.RootElement(), out);
    for (auto& path : out->paths) path = nullptr;  // borrowed from doc
    return true;
}
}
int Attack::Load(const string& path, uint32_t load_flags) {
    TiXmlDocument doc;
    if (!LoadXMLRetryable(doc, path, "Attack") || !doc.RootElement()) return kLoadErrorMissingFile;
    clear();
    LichAttack a{};
    lich_attack(doc.RootElement(), &a);
    string* fields[] = {&unblocked_anim_path,&blocked_anim_path,&throw_anim_path,&thrown_anim_path,
                        &thrown_counter_anim_path,&alternate,&special,&reaction,&materialevent};
    for (int i=0;i<9;++i) if (a.paths[i]) *fields[i]=a.paths[i];
    height=AttackHeight(a.height);
    direction=AttackDirection(a.direction);
    swap_stance=a.flags[0];
    swap_stance_blocked=a.flags[1];
    unblockable=a.flags[2];
    flesh_unblockable=a.flags[3];
    mobile=a.flags[4];
    as_layer=a.flags[5];
    has_cut_plane=a.has_cut;
    has_stab_dir=a.has_stab;
    cut_plane_type=CutPlaneType(a.cut_type);
    stab_type=CutPlaneType(a.stab_type);
    for (int i=0;i<3;++i) {
        impact_dir[i]=a.impact[i];
        cut_plane[i]=a.cut[i];
        stab_dir[i]=a.stab[i];
    }
    for (int i=0;i<2;++i) {
        block_damage[i]=a.ranges[0][i];
        sharp_damage[i]=a.ranges[1][i];
        damage[i]=a.ranges[2][i];
        force[i]=a.ranges[3][i];
    }
    return kLoadOk;
}
