"""Retain texture/model ownership and asset access in Terrain."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/terrain.cpp"
_DIGESTS = {
    "0e19fda6b70b94fe4cec8aa2cea1fa246089abeeec9b5036a2e0f341fd9b71d2",
    "021e344e674e9eca3bc98dc0e00f91428a91027ba72585ea8b4a9813f4cafb30",
}


def patch(source):
    if sha256(source.encode()).hexdigest() not in _DIGESTS:
        raise ValueError("Review terrain.rs against terrain.cpp")

    def replace(start, stop, body):
        nonlocal source
        i = source.index(start)
        source = source[:i] + body + "\n" + source[source.index(stop, i):]

    replace("void Terrain::CalculateHighResVertices", "bool Terrain::LoadCachedSimplifiedTerrain",
            Path(__file__).with_suffix(".inc").read_text())
    replace("void TextureTerrainModel(Model &model, float size) {", "void Terrain::CalculateSimplifiedTerrain()", "")
    replace("float GetAlpha(const vec3 &v) {", "    terrain_patches.clear();", """
float GetAlpha(const vec3 &v) { return lich_terrain_alpha(v.entries); }
void Terrain::CalculatePatches() {
    Model& terrain_simplified_model=Models::Instance()->GetModel(model_id);
    const Model& model=terrain_simplified_model;
    const int patch_resolution=6;
    TerrainBins bins;
    auto& patch_vertex_ids=bins.regular;
    auto& edge_patch_vertex_ids=bins.edge;
    lich_terrain_patches(model.vertices.data(),model.vertices.size()/3,model.faces.data(),
                         model.faces.size()/3,model.min_coords.entries,model.max_coords.entries,&bins,receive_patch);
""")
    replace("    if (face == -1) {", "vec4 Terrain::SampleWeightMapAtPoint", """
    vec2 uv(0.0f);
    if (face>=0 && size_t(face)<model.faces.size()/3) {
        lich_terrain_uv(model.vertices.data(),model.vertices.size()/3,model.tex_coords.data(),
                        model.tex_coords.size()/2,model.faces.data()+3*size_t(face),
                        intersection_point.entries,uv.entries);
    }
    return uv;
}
""")
    replace("    int strongest_weight = 0;", "    const std::string &path = detail_maps_info",
            "    const int strongest_weight=lich_terrain_material(&weights[0]);")
    return source
