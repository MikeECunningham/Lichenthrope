"""Keep the original song queues, Ogg decoders and OpenAL buffer handles."""
from hashlib import sha256

SOURCE = "Source/Sound/soundtrack.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "4126ebff5ecf364afb275024482add4403757a9e7e3fa3bcd882666867229c98":
        raise ValueError("Review soundtrack.rs against the new music pipeline")
    def replace(before,after,text):
        nonlocal source
        i = source.index(before)
        j = source.index(after,i)
        source = source[:i]+text+source[j:]
    replace("static void ToHighResBufferSegment", "PlayedInterface::PlayedInterface", """
static_assert(sizeof(HighResBufferSegment)==32800 && sizeof(BufferSegment)==16416 &&
              sizeof(TransitionMixer)==16 && sizeof(LimiterAudioFilter)==65616,
              "PCM ABI mismatch");
extern "C" {
void lich_audio_widen(HighResBufferSegment*,const BufferSegment*);
void lich_audio_narrow(BufferSegment*,const HighResBufferSegment*);
void lich_audio_add(HighResBufferSegment*,const HighResBufferSegment*,bool);
void lich_channel_gain(BufferSegment*,int*,float*,float,float*,float);
void lich_master_gain(HighResBufferSegment*,int*,float*,float,float);
}
static void ToHighResBufferSegment(HighResBufferSegment& out, const BufferSegment& in) { lich_audio_widen(&out,&in); }
static void ToBufferSegment(BufferSegment& out, const HighResBufferSegment& in) { lich_audio_narrow(&out,&in); }

""")
    replace("    if (songbuf.data_size > 0) {", "    if (IsAtEnd())", """
    lich_channel_gain(&songbuf,&current_volume_step,&from_gain,target_gain,&current_gain,volume_change_per_second);

""")
    replace("        unsigned first_sample_count = first.FlatSampleCount();",
            "        int64_t pcm_pos = subsongs", """
        max_sample_count = std::max(max_sample_count, static_cast<unsigned>(second.FlatSampleCount()));
        lich_audio_add(&first,&second,subsongs[i]->GetGain() > 0.0f);

""")
    replace("void Soundtrack::PostProcessVolume", "void Soundtrack::Dispose", """void Soundtrack::PostProcessVolume(HighResBufferSegment* buffer) {
    lich_master_gain(buffer,&current_volume_step,&volume_start,volume_target,volume_change_per_second);
}

""")
    return source.replace("    int16_t active_layer_count = 0;", "")
