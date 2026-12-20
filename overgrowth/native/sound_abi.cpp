// Wolfire Games LLC, Apache-2.0. Bind native handles and local C++ lifetimes.
#include <Main/engine.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Main/scenegraph.h>
#include <Sound/soundplayinfo.h>
#include <Sound/threaded_sound_wrapper.h>
#include <Online/online.h>
#include <new>

static_assert(sizeof(SoundPlayInfo)==136 && offsetof(SoundPlayInfo,path)==48 &&
              offsetof(SoundPlayInfo,filter_info)==88 && offsetof(SoundPlayInfo,play_past_tick)==128,
              "playback::Sound");
static_assert(sizeof(SoundGroupPlayInfo)==208 && SoundFlags::kRelative==2,"playback::Group");
// Native layout assertions
#include <Online/Message/audio_play_group_priority_message.h>
#include <Online/Message/audio_play_sound_group_gain_message.h>
#include <Online/Message/audio_play_sound_group_message.h>
#include <Online/Message/audio_play_sound_group_relative_gain_message.h>
#include <Online/Message/audio_play_sound_group_relative_message.h>
#include <Online/Message/audio_play_sound_group_voice_message.h>
#include <Online/Message/audio_play_sound_impact_item_message.h>
#include <Online/Message/audio_play_sound_location_message.h>
#include <Online/Message/audio_play_sound_loop_at_location_message.h>
#include <Online/Message/audio_play_sound_loop_message.h>
#include <Online/Message/audio_play_sound_message.h>
#include <Online/Message/whoosh_sound_message.h>
#include <Online/Message/material_sound_event.h>
static_assert(sizeof(OnlineMessages::AudioPlayGroupPriorityMessage)==56,"AudioPlayGroupPriorityMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundGroupGainMessage)==56,"AudioPlaySoundGroupGainMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundGroupMessage)==56,"AudioPlaySoundGroupMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundGroupRelativeGainMessage)==48,"AudioPlaySoundGroupRelativeGainMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundGroupRelativeMessage)==40,"AudioPlaySoundGroupRelativeMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundGroupVoiceMessage)==48,"AudioPlaySoundGroupVoiceMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundImpactItemMessage)==40,"AudioPlaySoundImpactItemMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundLocationMessage)==56,"AudioPlaySoundLocationMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundLoopAtLocationMessage)==56,"AudioPlaySoundLoopAtLocationMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundLoopMessage)==48,"AudioPlaySoundLoopMessage");
static_assert(sizeof(OnlineMessages::AudioPlaySoundMessage)==40,"AudioPlaySoundMessage");
static_assert(sizeof(OnlineMessages::WhooshSoundMessage)==16,"WhooshSoundMessage");
static_assert(sizeof(OnlineMessages::MaterialSoundEvent)==64,"MaterialSoundEvent");
