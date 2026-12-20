// Altered Bullet 2.89. See overgrowth/BULLET-LICENSE.txt.
using SumBody = const btIParallelSumBody*;
extern "C" float lich_bt_parallel_sum(SumBody,int,int,int,
                                      void(*)(SumBody,int,int,int,int,float*));
btScalar btParallelSum(int begin,int end,int grain,const btIParallelSumBody& body) {
    return lich_bt_parallel_sum(&body,begin,end,grain,
        [](SumBody input,int first,int last,int width,int count,float* partial) {
            struct Sums final : btIParallelForBody {
                SumBody body;
                int begin,end,grain;
                float* dst;
                Sums(SumBody b,int i,int j,int g,float* p):body(b),begin(i),end(j),grain(g),dst(p){}
                void forLoop(int a,int b) const override {
                    for (int i=a;i<b;++i) {
                        int from = begin + i * grain;
                        dst[i] = body->sumLoop(from,from + std::min(grain,end-from));
                    }
                }
            } sums(input,first,last,width,partial);
            btParallelFor(0,count,1,sums);
        });
}
