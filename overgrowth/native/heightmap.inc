#include <climits>
#include <cstddef>
extern "C" {
bool lich_height_read(const char*,uint16_t,int*,int*,uint16_t*,void*,bool(*)(void*,const float*,size_t));
bool lich_height_write(const char*,int,int,uint16_t,const float*,size_t);
void lich_height_resample(const uint16_t*,size_t,size_t,float*,size_t,size_t);
float lich_height_sample(const float*,size_t,int,int,int,int,float,float,bool);
}
static bool lich_copy_heights(void* raw,const float* data,size_t n) {
    try { static_cast<std::vector<float>*>(raw)->assign(data,data+n); return true; }
    catch(...) { return false; }
}
static bool lich_decode_heights(const uint16_t* data,int w,int h,int width,int depth,std::vector<float>& out) {
    if(w<=0 || h<=0 || width<=0 || depth<=0 || width>INT_MAX/3/depth) return false;
    out.resize(size_t(width)*depth);
    lich_height_resample(data,w,h,out.data(),width,depth);
    return true;
}
bool HeightmapImage::ReadCacheFile(const std::string& file,uint16_t expected) {
    return lich_height_read(file.c_str(),expected,&width_,&depth_,&checksum_,&height_data_,lich_copy_heights);
}
void HeightmapImage::WriteCacheFile(const std::string& file) {
    if(!lich_height_write(file.c_str(),width_,depth_,checksum_,height_data_.data(),height_data_.size()))
        LOGW << "Unable to write height cache " << file << std::endl;
}
float HeightmapImage::GetHeight(int x,int z) const {
    return lich_height_sample(height_data_.data(),height_data_.size(),width_,depth_,x,z,0,0,false);
}
float HeightmapImage::GetHeightXZ(float x,float z) const {
    return lich_height_sample(height_data_.data(),height_data_.size(),width_,depth_,0,0,x,z,true);
}
