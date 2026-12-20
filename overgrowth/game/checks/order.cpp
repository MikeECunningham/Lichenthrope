// Compare equal-key order for both game algorithms at and around cutoffs,
// including long duplicate runs, narrow partitions and nontrivial moves.
#include "reference/vector_element.h"
#include <algorithm>
#include <cassert>
#include <cstdio>
#include <random>
#include <string>
#include <vector>

extern "C" void run(const lc::ElementOps*,void*,void*,bool);

extern "C" void pick(const lc::ElementOps*,void*,void*,void*);
struct Row {
    int key, serial;
    std::string text;
    bool operator==(const Row& b)const{return key==b.key && serial==b.serial && text==b.text;}
};
int main(){
    constexpr auto desc=lc::ElementLayout<Row,lc::Take|lc::Shift|lc::Destroy>::get();
    auto less=[](const Row& a,const Row& b){return a.key<b.key;};
    std::mt19937 rng(3872);
    size_t total=0;
    for(int i=0;i<4600;++i) {
        int n=i<3200?i/10:i<4560?int(rng()%1900):30000;
        std::vector<Row> src;
        for(int j=0;j<n;++j) {
            int keys[]={j,-j,j/5,j%3,std::min(j,n-j),int(rng()%20),0,int(rng()%n),j%2?j:n-j,int(rng())};
            src.push_back({keys[i%10],j,std::string(j%64,'a'+j%26)});
        }
        auto expected=src,actual=src;
        auto pos=static_cast<int>((13ull*i)%(n+1));
        std::nth_element(expected.begin(),expected.begin()+pos,expected.end(),less);
        pick(&desc,actual.data(),actual.data()+pos,actual.data()+n);
        assert(expected==actual);
        total+=n;
        for(bool stable:{false,true}){
            auto expected=src,actual=src;
            if(stable)std::stable_sort(expected.begin(),expected.end(),less);
            else std::sort(expected.begin(),expected.end(),less);
            run(&desc,actual.data(),actual.data()+n,stable);
            assert(expected==actual);
            total+=n;
        }
    }
    printf("Compared %zu records including tie order and owned strings\n",total);
}
