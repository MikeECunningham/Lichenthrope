// ABI storage, native library calls and class dispatch for Sound/al_audio.
// Game logic lives in ../src/sound/al_audio.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: al_audio.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "al_audio.h"

#include <Sound/soundlogging.h>
#include <Sound/Loader/ogg_loader.h>

#include <Internal/error.h>
#include <Internal/timer.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Compat/fileio.h>
#include <Memory/allocation.h>
#include <Math/vec3math.h>
#include <Threading/sdl_wrapper.h>
#include <Utility/strings.h>

#ifdef WIN32
#define NOMINMAX
#include <windows.h>
#endif

#ifndef WIN32
#include <unistd.h>
#endif

#include <memory.h>
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <cmath>
#include <cerrno>

/*******************************************************************
   staticEmitter class - internal class for playing sounds.
*******************************************************************/
class StaticEmitter : public AudioEmitter {
   private:
    bool m_looping;
    vec3 m_position;
    vec3 m_velocity;
    float m_volume;
    float m_pitch_mul;
    float m_volume_mult;
    float m_max_distance;
    vec3 m_occlusion_position;
    unsigned char m_priority;
};


void LowPassFilter(ALenum format, ALvoid *data, ALsizei size);

bool ParseWAV(const char *file_data, ALenum &format, ALvoid *&data, ALsizei &size, ALsizei &freq);

bool GenerateEmptyData(ALenum &format, ALvoid *&data, ALsizei &size, ALsizei &freq);

bool LoadWAVFromFile(const char *file_path, ALenum &format, ALvoid *&data, ALsizei &size, ALsizei &freq);

float GetRolloffFromMaxDistance(float max_distance);

std::string GetALErrorString(ALenum err);






/*
bool FFTConvolutionFilter::Load( const std::string &path )
{
    ALsizei size,freq;
    ALenum    format;
    ALvoid    *data = NULL;

    char abs_path[kPathSize];
    FindFilePath(path.c_str(), abs_path, kPathSize, kDataPaths | kModPaths);

    if( LoadWAVFromFile(abs_path, format, data, size, freq) ) {
        if( data )
        {
            unsigned bytes_per_channel_sample = 1;
            if(format == AL_FORMAT_MONO16 || format == AL_FORMAT_STEREO16){
                bytes_per_channel_sample = 2;
            }

            unsigned channels = 1;
            if(format == AL_FORMAT_STEREO8 || format == AL_FORMAT_STEREO16){
                channels = 2;
            }

            if(bytes_per_channel_sample == 2 && channels == 1){
                int16_t* data_dbyte = (int16_t*)data;
                filter.resize(size/2);
                for(int i=0; i<size/2; i++){
                    filter[i] = data_dbyte[i];// / 32767.0f;
                }
            } else {
                LOGE << "Filter is not 16-bit mono: " << path.c_str() << std::endl;
                OG_FREE(data);
                data = NULL;
                return false;
            }
        } else {
            LOGE << "Unable to load convolution filter from " << path << std::endl;
            return false;
        }
    } else {
        LOGE << "Unable to load wav file for FFTConvolution filter" << std::endl;
        return false;
    }

    OG_FREE(data);
    return true;
}

void FFTConvolutionFilter::Apply( AudioBufferData &abd, std::vector<int16_t> *output_new)
{
    if(abd.channels > 1){
        return;
    }
    int16_t* samples = (int16_t*)abd.data;
    int length1 = abd.num_bytes/abd.bytes_per_channel_sample;
    int length2 = filter.size();

    float gain = 0.2f;

    int i;
    float *in;
    float *in2;
    int n;
    int nc;
    fftwf_complex *out1;
    fftwf_complex *out2;
    fftwf_plan plan_backward;
    fftwf_plan plan_forward;

    int long_length = length1+length2-1;

    n = long_length;
    nc = ( n / 2 ) + 1;
    in = (float*)fftwf_malloc ( sizeof ( float ) * n );
    for ( i = 0; i < length1; i++ )
    {
        in[i] = samples[i];
    }
    for ( i = length1; i < n; i++ )
    {
        in[i] = 0;
    }
    out1 = (fftwf_complex*)fftwf_malloc ( sizeof ( fftwf_complex ) * nc );
    plan_forward = fftwf_plan_dft_r2c_1d ( n, in, out1, FFTW_ESTIMATE );
    fftwf_execute ( plan_forward );
    fftwf_destroy_plan ( plan_forward );
    fftwf_free ( in );

    in = (float*)fftwf_malloc ( sizeof ( float ) * n );
    for ( i = 0; i < length2; i++ )
    {
        in[i] = filter[i];
    }
    for ( i = length2; i < n; i++ )
    {
        in[i] = 0;
    }
    out2 = (fftwf_complex*)fftwf_malloc ( sizeof ( fftwf_complex ) * nc );
    plan_forward = fftwf_plan_dft_r2c_1d ( n, in, out2, FFTW_ESTIMATE );
    fftwf_execute ( plan_forward );
    fftwf_destroy_plan ( plan_forward );
    fftwf_free ( in );

    float new_r;
    float new_i;
    float scale = 1/(float)n*gain;
    for (i = 0;i<nc;i++){
        new_r = (out1[i][0]*out2[i][0] - out1[i][1]*out2[i][1])*scale;
        new_i = (out1[i][1]*out2[i][0] + out1[i][0]*out2[i][1])*scale;

        out1[i][0] = new_r;
        out1[i][1] = new_i;
    }

    //Set up an array to hold the backtransformed data IN2,
    //get a "plan", and execute the plan to backtransform the OUT
    //FFT coefficients to IN2.

    in2 = (float*)fftwf_malloc ( sizeof ( float ) * n );
    plan_backward = fftwf_plan_dft_c2r_1d ( n, out1, in2, FFTW_ESTIMATE );
    fftwf_execute ( plan_backward );

    for (i = 0; i < length1; i++ )
    {
        samples[i] = (int16_t)(in2[i]/n);
    }

    if(output_new){
        std::vector<int16_t> &output = (*output_new);
        output.resize(long_length);
        for (i = 0; i < long_length; i++ )
        {
            output[i] = (int16_t)(in2[i]/n);
        }
    }

    fftwf_destroy_plan ( plan_backward );
    fftwf_free ( in2 );
    fftwf_free ( out1 );
    fftwf_free ( out2 );

    return;
}
*/

namespace { namespace check_STATIC_EMITTER_M_LOOPING { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_looping)==64, "Check STATIC_EMITTER_M_LOOPING offset"); } }
namespace { namespace check_STATIC_EMITTER_M_VOLUME { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_volume)==92, "Check STATIC_EMITTER_M_VOLUME offset"); } }
namespace { namespace check_STATIC_EMITTER_M_PITCH_MUL { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_pitch_mul)==96, "Check STATIC_EMITTER_M_PITCH_MUL offset"); } }
namespace { namespace check_STATIC_EMITTER_M_VOLUME_MULT { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_volume_mult)==100, "Check STATIC_EMITTER_M_VOLUME_MULT offset"); } }
namespace { namespace check_STATIC_EMITTER_M_MAX_DISTANCE { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_max_distance)==104, "Check STATIC_EMITTER_M_MAX_DISTANCE offset"); } }
namespace { namespace check_STATIC_EMITTER_M_PRIORITY { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_priority)==120, "Check STATIC_EMITTER_M_PRIORITY offset"); } }
namespace { namespace check_AUDIO_EMITTER_FLAGS { using lc_type=AudioEmitter; static_assert(__builtin_offsetof(lc_type, flags_)==12, "Check AUDIO_EMITTER_FLAGS offset"); } }
namespace { namespace check_STATIC_EMITTER_M_POSITION { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_position)==68, "Check STATIC_EMITTER_M_POSITION offset"); } }
namespace { namespace check_STATIC_EMITTER_M_OCCLUSION_POSITION { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_occlusion_position)==108, "Check STATIC_EMITTER_M_OCCLUSION_POSITION offset"); } }
namespace { namespace check_STATIC_EMITTER_M_VELOCITY { using lc_type=StaticEmitter; static_assert(__builtin_offsetof(lc_type, m_velocity)==80, "Check STATIC_EMITTER_M_VELOCITY offset"); } }
namespace { namespace check_AUDIO_EMITTER_M_AUDIO { using lc_type=AudioEmitter; static_assert(__builtin_offsetof(lc_type, m_audio)==56, "Check AUDIO_EMITTER_M_AUDIO offset"); } }
namespace { namespace check_AL_AUDIO_M_DEVICE { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_device)==0, "Check AL_AUDIO_M_DEVICE offset"); } }
namespace { namespace check_AL_AUDIO_M_CONTEXT { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_context)==8, "Check AL_AUDIO_M_CONTEXT offset"); } }
namespace { namespace check_AL_AUDIO_PRIORITY_LEVELS { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, priority_levels)==16, "Check AL_AUDIO_PRIORITY_LEVELS offset"); } }
namespace { namespace check_AL_AUDIO_M_SOURCES { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_sources)==24, "Check AL_AUDIO_M_SOURCES offset"); } }
namespace { namespace check_AL_AUDIO_M_BUFFERS { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_buffers)==104, "Check AL_AUDIO_M_BUFFERS offset"); } }
namespace { namespace check_AL_AUDIO_AVAILABLE_DEVICE_LIST { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, available_device_list)==152, "Check AL_AUDIO_AVAILABLE_DEVICE_LIST offset"); } }
namespace { namespace check_AL_AUDIO_USED_DEVICE { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, used_device)==176, "Check AL_AUDIO_USED_DEVICE offset"); } }
namespace { namespace check_AL_AUDIO_PREFERRED_DEVICE { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, preferred_device)==208, "Check AL_AUDIO_PREFERRED_DEVICE offset"); } }
namespace { namespace check_AL_AUDIO_M_HANDLE_CTR { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_handle_ctr)==240, "Check AL_AUDIO_M_HANDLE_CTR offset"); } }
namespace { namespace check_AL_AUDIO_M_HANDLES { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_handles)==248, "Check AL_AUDIO_M_HANDLES offset"); } }
namespace { namespace check_AL_AUDIO_M_STREAMERS { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_streamers)==296, "Check AL_AUDIO_M_STREAMERS offset"); } }
namespace { namespace check_AL_AUDIO_M_REFERENCE_DISTANCE { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_reference_distance)==344, "Check AL_AUDIO_M_REFERENCE_DISTANCE offset"); } }
namespace { namespace check_AL_AUDIO_M_GAIN { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_gain)==348, "Check AL_AUDIO_M_GAIN offset"); } }
namespace { namespace check_AL_AUDIO_M_PITCH { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, m_pitch)==352, "Check AL_AUDIO_M_PITCH offset"); } }
namespace { namespace check_AL_AUDIO_LISTENER_POS { using lc_type=alAudio; static_assert(__builtin_offsetof(lc_type, listener_pos)==356, "Check AL_AUDIO_LISTENER_POS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<AudioEmitter *const, alAudio::basicLink *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_AUDIO_EMITTER_HANDLE { using lc_type=AudioEmitter; static_assert(__builtin_offsetof(lc_type, handle)==16, "Check AUDIO_EMITTER_HANDLE offset"); } }
namespace { namespace check_FILTER_INFO_PATH { using lc_type=FilterInfo; static_assert(__builtin_offsetof(lc_type, path)==0, "Check FILTER_INFO_PATH offset"); } }
namespace { namespace check_AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE { using lc_type=AudioBufferData; static_assert(__builtin_offsetof(lc_type, bytes_per_channel_sample)==4, "Check AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE offset"); } }
namespace { namespace check_AUDIO_BUFFER_DATA_CHANNELS { using lc_type=AudioBufferData; static_assert(__builtin_offsetof(lc_type, channels)==0, "Check AUDIO_BUFFER_DATA_CHANNELS offset"); } }
namespace { namespace check_AUDIO_BUFFER_DATA_NUM_BYTES { using lc_type=AudioBufferData; static_assert(__builtin_offsetof(lc_type, num_bytes)==16, "Check AUDIO_BUFFER_DATA_NUM_BYTES offset"); } }
namespace { namespace check_AUDIO_BUFFER_DATA_DATA { using lc_type=AudioBufferData; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AUDIO_BUFFER_DATA_DATA offset"); } }
namespace { namespace check_FILTER_INFO_TYPE { using lc_type=FilterInfo; static_assert(__builtin_offsetof(lc_type, type)==36, "Check FILTER_INFO_TYPE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned long, AudioEmitter *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_LOOPING { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, looping)==44, "Check SOUND_PLAY_INFO_LOOPING offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_FLAGS { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==45, "Check SOUND_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_MAX_DISTANCE { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, max_distance)==40, "Check SOUND_PLAY_INFO_MAX_DISTANCE offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_FILTER_INFO { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, filter_info)==88, "Check SOUND_PLAY_INFO_FILTER_INFO offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PRIORITY { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==46, "Check SOUND_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_VOLUME { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, volume)==28, "Check SOUND_PLAY_INFO_VOLUME offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PITCH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, pitch)==24, "Check SOUND_PLAY_INFO_PITCH offset"); } }
namespace { namespace check_AUDIO_EMITTER_DISPLAY_NAME { using lc_type=AudioEmitter; static_assert(__builtin_offsetof(lc_type, display_name)==24, "Check AUDIO_EMITTER_DISPLAY_NAME offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_VOLUME_MULT { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, volume_mult)==32, "Check SOUND_PLAY_INFO_VOLUME_MULT offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_MAX_GAIN { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, max_gain)==36, "Check SOUND_PLAY_INFO_MAX_GAIN offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::pair<std::string, std::string>, ReferenceCounter<alAudioBuffer>>; static_assert(__builtin_offsetof(lc_type, second)==64, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_STREAMER_LINK_M_STREAMER { using lc_type=alAudio::streamerLink; static_assert(__builtin_offsetof(lc_type, m_streamer)==192, "Check STREAMER_LINK_M_STREAMER offset"); } }
namespace { namespace check_STREAMER_LINK_M_BUFFERS { using lc_type=alAudio::streamerLink; static_assert(__builtin_offsetof(lc_type, m_buffers)==168, "Check STREAMER_LINK_M_BUFFERS offset"); } }
namespace { namespace check_BASIC_LINK_M_SOURCE { using lc_type=alAudio::basicLink; static_assert(__builtin_offsetof(lc_type, m_source)==8, "Check BASIC_LINK_M_SOURCE offset"); } }
namespace { namespace check_STATIC_LINK_M_EMITTER { using lc_type=alAudio::staticLink; static_assert(__builtin_offsetof(lc_type, m_emitter)==184, "Check STATIC_LINK_M_EMITTER offset"); } }
namespace { namespace check_STATIC_LINK_PLAY_ON_TICK { using lc_type=alAudio::staticLink; static_assert(__builtin_offsetof(lc_type, play_on_tick)==192, "Check STATIC_LINK_PLAY_ON_TICK offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PLAY_PAST_TICK { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, play_past_tick)==128, "Check SOUND_PLAY_INFO_PLAY_PAST_TICK offset"); } }
namespace { namespace check_STATIC_LINK_PLAYED { using lc_type=alAudio::staticLink; static_assert(__builtin_offsetof(lc_type, played)==196, "Check STATIC_LINK_PLAYED offset"); } }
namespace { namespace check_BASIC_LINK_SPI { using lc_type=alAudio::basicLink; static_assert(__builtin_offsetof(lc_type, spi)==24, "Check BASIC_LINK_SPI offset"); } }
namespace { namespace check_STATIC_LINK_M_BUFFER { using lc_type=alAudio::staticLink; static_assert(__builtin_offsetof(lc_type, m_buffer)==168, "Check STATIC_LINK_M_BUFFER offset"); } }
namespace { namespace check_SIMPLE_FIR_FILTER_FILTER { using lc_type=SimpleFIRFilter; static_assert(__builtin_offsetof(lc_type, filter)==8, "Check SIMPLE_FIR_FILTER_FILTER offset"); } }
static_assert(std::has_virtual_destructor<StaticEmitter>::value, "Check static_emitter delete");
static_assert(std::has_virtual_destructor<alAudio::basicLink>::value, "Check al_audio_basic_link delete");
static_assert(std::has_virtual_destructor<oggLoader>::value, "Check oggLoader destruction");
static_assert(std::has_virtual_destructor<SimpleFIRFilter>::value, "Check SimpleFIRFilter destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<AudioEmitter *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<short>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<AudioEmitter *, alAudio::basicLink *>) == 48, "container ABI");
static_assert(sizeof(std::map<std::pair<std::string, std::string>, ReferenceCounter<alAudioBuffer>>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned long, AudioEmitter *>) == 48, "container ABI");
static_assert(sizeof(std::vector<AudioEmitter *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(AudioEmitter *) == 8, "Element size for AudioEmitter *");
static_assert(sizeof(short) == 2, "Element size for short");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<unsigned long, AudioEmitter *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<unsigned long, AudioEmitter *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned long, AudioEmitter *>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<AudioEmitter *, alAudio::basicLink *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<AudioEmitter *, alAudio::basicLink *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<AudioEmitter *, alAudio::basicLink *>>::Value,second)==8, "Rust Tree node");


#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(audio, audio_emitter_get_pitch_multiplier, AudioEmitter, &AudioEmitter::GetPitchMultiplier, LichField::scalar);
LICH_SLOT(audio, audio_emitter_get_volume, AudioEmitter, &AudioEmitter::GetVolume, LichField::scalar);
LICH_SLOT(audio, audio_emitter_set_occlusion_position, AudioEmitter, &AudioEmitter::SetOcclusionPosition, LichField::none, LichField::address);
LICH_SLOT(audio, audio_emitter_set_pitch_multiplier, AudioEmitter, &AudioEmitter::SetPitchMultiplier, LichField::none, LichField::scalar);
LICH_SLOT(audio, audio_emitter_set_position, AudioEmitter, &AudioEmitter::SetPosition, LichField::none, LichField::address);
LICH_SLOT(audio, audio_emitter_set_velocity, AudioEmitter, &AudioEmitter::SetVelocity, LichField::none, LichField::address);
LICH_SLOT(audio, audio_emitter_set_volume, AudioEmitter, &AudioEmitter::SetVolume, LichField::none, LichField::scalar);
LICH_SLOT(audio, audio_emitter_set_volume_mult, AudioEmitter, &AudioEmitter::SetVolumeMult, LichField::none, LichField::scalar);
LICH_SLOT(audio, audio_emitter_unsubscribe, AudioEmitter, &AudioEmitter::Unsubscribe, LichField::none);
LICH_SLOT(audio, audio_streamer_required_buffers, audioStreamer, &audioStreamer::required_buffers, LichField::wide);
LICH_SLOT(audio, audio_streamer_stop, audioStreamer, &audioStreamer::Stop, LichField::none);
LICH_SLOT(audio, basic_link_get_audio_emitter, alAudio::basicLink, &alAudio::basicLink::get_audioEmitter, LichField::address);
LICH_SLOT(audio, basic_link_stop, alAudio::basicLink, &alAudio::basicLink::stop, LichField::none);
LICH_SLOT(audio, basic_link_update, alAudio::basicLink, &alAudio::basicLink::update, LichField::none, LichField::scalar, LichField::word);
LICH_SLOT(audio, ogg_loader_get_channels, oggLoader, &oggLoader::get_channels, LichField::wide);
LICH_SLOT(audio, ogg_loader_get_sample_count, oggLoader, &oggLoader::get_sample_count, LichField::wide);
LICH_SLOT(audio, ogg_loader_get_sample_rate, oggLoader, &oggLoader::get_sample_rate, LichField::word);
LICH_SLOT(audio, ogg_loader_stream_buffer_int16, oggLoader, &oggLoader::stream_buffer_int16, LichField::word, LichField::address, LichField::word);

static_assert(__builtin_offsetof(alAudio::basicLink, m_discard) == 160 && sizeof(((alAudio::basicLink*)nullptr)->m_discard) == 1, "Check BASIC_LINK_DISCARD view");

static_assert(sizeof(char) == 1 && std::is_trivially_destructible<char>::value, "Rust allocation layout");
LICH_SLOT(audio, audio_emitter_get_velocity, AudioEmitter, &AudioEmitter::GetVelocity, LichField::address);
LICH_SLOT(audio, audio_emitter_get_direction, AudioEmitter, &AudioEmitter::GetDirection, LichField::none, LichField::address);
LICH_SLOT(audio, audio_emitter_keep_playing, AudioEmitter, &AudioEmitter::KeepPlaying, LichField::flag);
LICH_SLOT(audio, audio_emitter_get_position, AudioEmitter, static_cast<bool (AudioEmitter::*)(vec3&)>(&AudioEmitter::GetPosition), LichField::flag, LichField::address);
LICH_SLOT(audio, basic_link_update_position, alAudio::basicLink, &alAudio::basicLink::update_position, LichField::none);
LICH_SLOT(audio, basic_link_is_transient, alAudio::basicLink, &alAudio::basicLink::is_transient, LichField::flag);
LICH_SLOT(audio, filter_load, AudioFilter, &AudioFilter::Load, LichField::flag, LichField::address);
LICH_SLOT(audio, filter_apply, AudioFilter, &AudioFilter::Apply, LichField::none, LichField::address, LichField::address);

#include "value_method.h"
LICH_VALUE(priority, AudioEmitter, GetPriority, unsigned char);

using EmitterPosition = const vec3 (AudioEmitter::*)();
extern "C" constexpr EmitterPosition lich_vmethod_values_emitter_position = &AudioEmitter::GetPosition;
static_assert(sizeof(EmitterPosition) == 2 * sizeof(void*) && alignof(EmitterPosition) == alignof(void*) &&
              lich_direct_value<vec3,3>(), "Emitter position");

static_assert(sizeof(AudioEmitter)==64 && offsetof(AudioEmitter,uid)==8);
static_assert(sizeof(audioStreamer)==64 && sizeof(StaticEmitter)==128);

// Non-trivial C++ by-value arguments have a caller-owned temporary
// passed by address. Verify both the pointee and the actual member type.
static_assert(sizeof(rc_alAudioBuffer)==16 && !std::is_trivially_copyable<rc_alAudioBuffer>::value);
static_assert(std::is_same<decltype(&audioStreamer::update),void(audioStreamer::*)(rc_alAudioBuffer)>::value);
namespace lich_method {
template<> struct field<rc_alAudioBuffer> { static constexpr Field value = Field::address; };
}
LICH_SLOT(audio, audio_streamer_update, audioStreamer, &audioStreamer::update, LichField::none, LichField::address);

static_assert(sizeof(alAudio::basicLink)==168 && sizeof(SoundPlayInfo)==136);
static_assert(sizeof(alAudio::staticLink)==200 && sizeof(alAudio::streamerLink)==200);
static_assert(sizeof(SimpleFIRFilter)==32);
LICH_SLOT(audio, audio_emitter_is_transient, AudioEmitter, &AudioEmitter::IsTransient, LichField::flag);
