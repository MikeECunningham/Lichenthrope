// A stream of mono and interleaved stereo music segments with staggered ends.
#include <Sound/AudioFilters/transition_mixer.h>
#include <Sound/AudioFilters/limiter_audio_filter.h>
#include <algorithm>
#include <random>
#include <cassert>
#include <cstdio>
#include <new>
#include <utility>
#include "music.inc"
template<class T> void send(T sample) { int32_t value=sample; fwrite(&value,4,1,stdout); }
template<class T> void record(const T& block) {
    send(block.sample_rate);send(block.channels);send(block.data_size);
    send(block.FullSampleCount());send(block.FlatSampleCount());send(block.SampleSize());
    for (size_t i=0; i<block.FlatSampleCount(); ++i) {
        int32_t x;
        if (block.SampleSize()==4) memcpy(&x,block.buf+i*4,4);
        else {int16_t val; memcpy(&val,block.buf+i*2,2);x=val;}
        send(x);
    }
}
int main(){
    std::mt19937 rng(98437);
    for (size_t ch:{1,2}) for (auto kind:{TransitionMixer::Linear,TransitionMixer::Sinusoid}) {
        // Start with a zeroed hold count, as for static engine instances.
        alignas(LimiterAudioFilter) unsigned char storage[sizeof(LimiterAudioFilter)]={};
        auto* limiter=new(storage) LimiterAudioFilter();
        TransitionMixer mixer(kind,0.7f);
        int track_step=0,master_step=0;
        float start=0.1f, gain=0.1f,volume=0.25f;
        for(int k=0;k<90;++k) {
            if (k==45){limiter->Reset();mixer.Reset();}
            BufferSegment music;
            music.sample_rate=44100;music.channels=ch;
            music.data_size=ch*2*(k==0?4096:(rng()%1536));
            for (size_t i=0;i<music.data_size;++i)music.buf[i]=char(rng());
            track(music,track_step,start,0.96f,gain,1.0f);
            record(music);
            HighResBufferSegment input,other,out;
            ToHighResBufferSegment(input,music);
            other.channels=ch;other.sample_rate=44100;
            other.data_size=4*ch*(rng()%1024);
            for(size_t i=0;i<other.data_size;i+=4){
                int x=int(rng()%92000)-46000;memcpy(other.buf+i,&x,4);
            }
            send(mixer.Step(&out,&input,&other));
            record(out);
            master(out,master_step,volume,1.f,1.f);
            record(out);
            BufferSegment narrowed;
            ToBufferSegment(narrowed,out);
            record(narrowed);
            limiter->Step(&out);
            record(out);
        }
        limiter->~LimiterAudioFilter();
    }
}
