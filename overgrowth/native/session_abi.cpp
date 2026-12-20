// Apache-2.0. Layout contracts for session messages delivered by Rust.
#include <Main/engine.h>
#include <Online/online.h>
// Native layout assertions
#include <Online/Message/test_message.h>
#include <Online/Message/chat_entry_message.h>
#include <Online/Message/send_level_message.h>
#include <Online/Message/remove_player_state.h>
#include <Online/Message/remove_object.h>
#include <Online/Message/set_object_enabled_message.h>
#include <Online/Message/script_message.h>
#include <Online/Message/campaign_scale.h>
#include <Online/Message/pcs_build_version_request_message.h>
#include <Online/Message/pcs_build_version_message.h>
#include <Online/Message/pcs_loading_completed_message.h>
static_assert(sizeof(OnlineMessages::TestMessage)==40,"TestMessage");
static_assert(sizeof(OnlineMessages::ChatEntryMessage)==40,"ChatEntryMessage");
static_assert(sizeof(OnlineMessages::SendLevelMessage)==40,"SendLevelMessage");
static_assert(sizeof(OnlineMessages::RemovePlayerState)==12,"RemovePlayerState");
static_assert(sizeof(OnlineMessages::RemoveObject)==16,"RemoveObject");
static_assert(sizeof(OnlineMessages::SetObjectEnabledMessage)==16,"SetObjectEnabledMessage");
static_assert(sizeof(OnlineMessages::ScriptMessage)==80,"ScriptMessage");
static_assert(sizeof(OnlineMessages::CampaignScale)==40,"CampaignScale");
static_assert(sizeof(OnlineMessages::PCSBuildVersionRequestMessage)==8,"PCSBuildVersionRequestMessage");
static_assert(sizeof(OnlineMessages::PCSBuildVersionMessage)==48,"PCSBuildVersionMessage");
static_assert(sizeof(OnlineMessages::PCSLoadingCompletedMessage)==40,"PCSLoadingCompletedMessage");
