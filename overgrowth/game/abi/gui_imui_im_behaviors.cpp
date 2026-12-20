// ABI storage, native library calls and class dispatch for GUI/IMUI/im_behaviors.
// Game logic lives in ../src/gui/imui/im_behaviors.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_behaviors.cpp
//      Developer: Wolfire Games LLC
//    Description: A collection of useful behaviors for the UI tools
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#include "im_behaviors.h"

namespace { namespace check_IM_FADE_IN_ELAPSED { using lc_type=IMFadeIn; static_assert(__builtin_offsetof(lc_type, elapsed)==32, "Check IM_FADE_IN_ELAPSED offset"); } }
namespace { namespace check_IM_FADE_IN_TWEEN_TYPE { using lc_type=IMFadeIn; static_assert(__builtin_offsetof(lc_type, tweenType)==24, "Check IM_FADE_IN_TWEEN_TYPE offset"); } }
namespace { namespace check_IM_FADE_IN_TWEENER { using lc_type=IMFadeIn; static_assert(__builtin_offsetof(lc_type, tweener)==16, "Check IM_FADE_IN_TWEENER offset"); } }
namespace { namespace check_IM_FADE_IN_TARGET_TIME { using lc_type=IMFadeIn; static_assert(__builtin_offsetof(lc_type, targetTime)==40, "Check IM_FADE_IN_TARGET_TIME offset"); } }
namespace { namespace check_IM_FADE_IN_ORIGINAL_ALPHA { using lc_type=IMFadeIn; static_assert(__builtin_offsetof(lc_type, originalAlpha)==48, "Check IM_FADE_IN_ORIGINAL_ALPHA offset"); } }
namespace { namespace check_IM_MOVE_IN_TWEEN_TYPE { using lc_type=IMMoveIn; static_assert(__builtin_offsetof(lc_type, tweenType)==24, "Check IM_MOVE_IN_TWEEN_TYPE offset"); } }
namespace { namespace check_IM_MOVE_IN_ELAPSED { using lc_type=IMMoveIn; static_assert(__builtin_offsetof(lc_type, elapsed)==32, "Check IM_MOVE_IN_ELAPSED offset"); } }
namespace { namespace check_IM_MOVE_IN_TARGET_TIME { using lc_type=IMMoveIn; static_assert(__builtin_offsetof(lc_type, targetTime)==40, "Check IM_MOVE_IN_TARGET_TIME offset"); } }
namespace { namespace check_IM_MOVE_IN_TWEENER { using lc_type=IMMoveIn; static_assert(__builtin_offsetof(lc_type, tweener)==16, "Check IM_MOVE_IN_TWEENER offset"); } }
namespace { namespace check_IM_MOVE_IN_OFFSET { using lc_type=IMMoveIn; static_assert(__builtin_offsetof(lc_type, offset)==48, "Check IM_MOVE_IN_OFFSET offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, elapsed)==40, "Check IM_CHANGE_TEXT_FADE_OUT_IN_ELAPSED offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT_TYPE { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerOutType)==32, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT_TYPE offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN_TYPE { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerInType)==36, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN_TYPE offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerOut)==16, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_OUT offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerIn)==24, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TWEENER_IN offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, targetTime)==48, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TIME offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TEXT { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, targetText)==64, "Check IM_CHANGE_TEXT_FADE_OUT_IN_TARGET_TEXT offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, fadeAwayDone)==96, "Check IM_CHANGE_TEXT_FADE_OUT_IN_FADE_AWAY_DONE offset"); } }
namespace { namespace check_IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA { using lc_type=IMChangeTextFadeOutIn; static_assert(__builtin_offsetof(lc_type, originalAlpha)==56, "Check IM_CHANGE_TEXT_FADE_OUT_IN_ORIGINAL_ALPHA offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, elapsed)==40, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_ELAPSED offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT_TYPE { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerOutType)==32, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT_TYPE offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN_TYPE { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerInType)==36, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN_TYPE offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerOut)==16, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_OUT offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, tweenerIn)==24, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TWEENER_IN offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, targetTime)==48, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_TIME offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_IMAGE { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, targetImage)==64, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_TARGET_IMAGE offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, fadeAwayDone)==96, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_FADE_AWAY_DONE offset"); } }
namespace { namespace check_IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA { using lc_type=IMChangeImageFadeOutIn; static_assert(__builtin_offsetof(lc_type, originalAlpha)==56, "Check IM_CHANGE_IMAGE_FADE_OUT_IN_ORIGINAL_ALPHA offset"); } }
namespace { namespace check_IM_PULSE_ALPHA_SPEED { using lc_type=IMPulseAlpha; static_assert(__builtin_offsetof(lc_type, speed)==24, "Check IM_PULSE_ALPHA_SPEED offset"); } }
namespace { namespace check_IM_PULSE_ALPHA_MID_POINT { using lc_type=IMPulseAlpha; static_assert(__builtin_offsetof(lc_type, midPoint)==16, "Check IM_PULSE_ALPHA_MID_POINT offset"); } }
namespace { namespace check_IM_PULSE_ALPHA_DIFFERENCE { using lc_type=IMPulseAlpha; static_assert(__builtin_offsetof(lc_type, difference)==20, "Check IM_PULSE_ALPHA_DIFFERENCE offset"); } }
namespace { namespace check_IM_PULSE_ALPHA_ELAPSED_TIME { using lc_type=IMPulseAlpha; static_assert(__builtin_offsetof(lc_type, elapsedTime)==32, "Check IM_PULSE_ALPHA_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_PULSE_BORDER_ALPHA_SPEED { using lc_type=IMPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, speed)==24, "Check IM_PULSE_BORDER_ALPHA_SPEED offset"); } }
namespace { namespace check_IM_PULSE_BORDER_ALPHA_MID_POINT { using lc_type=IMPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, midPoint)==16, "Check IM_PULSE_BORDER_ALPHA_MID_POINT offset"); } }
namespace { namespace check_IM_PULSE_BORDER_ALPHA_DIFFERENCE { using lc_type=IMPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, difference)==20, "Check IM_PULSE_BORDER_ALPHA_DIFFERENCE offset"); } }
namespace { namespace check_IM_PULSE_BORDER_ALPHA_ELAPSED_TIME { using lc_type=IMPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, elapsedTime)==32, "Check IM_PULSE_BORDER_ALPHA_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_TWEEN_TYPE { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, tweenType)==88, "Check IM_MOUSE_OVER_SCALE_TWEEN_TYPE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_ELAPSED { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, elapsed)==96, "Check IM_MOUSE_OVER_SCALE_ELAPSED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_TARGET_TIME { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, targetTime)==104, "Check IM_MOUSE_OVER_SCALE_TARGET_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_TWEENER { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, tweener)==80, "Check IM_MOUSE_OVER_SCALE_TWEENER offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_OFFSET { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, offset)==112, "Check IM_MOUSE_OVER_SCALE_OFFSET offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_OLD_X { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, oldX)==116, "Check IM_MOUSE_OVER_SCALE_OLD_X offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_OLD_Y { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, oldY)==120, "Check IM_MOUSE_OVER_SCALE_OLD_Y offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_ELAPSED_TIME { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, elapsedTime)==64, "Check IM_MOUSE_OVER_SCALE_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SCALE_SPEED { using lc_type=IMMouseOverScale; static_assert(__builtin_offsetof(lc_type, speed)==72, "Check IM_MOUSE_OVER_SCALE_SPEED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_TWEEN_TYPE { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, tweenType)==88, "Check IM_MOUSE_OVER_MOVE_TWEEN_TYPE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_ELAPSED { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, elapsed)==96, "Check IM_MOUSE_OVER_MOVE_ELAPSED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_TARGET_TIME { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, targetTime)==104, "Check IM_MOUSE_OVER_MOVE_TARGET_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_TWEENER { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, tweener)==80, "Check IM_MOUSE_OVER_MOVE_TWEENER offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_ELAPSED_TIME { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, elapsedTime)==64, "Check IM_MOUSE_OVER_MOVE_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_SPEED { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, speed)==72, "Check IM_MOUSE_OVER_MOVE_SPEED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_MOVE_OFFSET { using lc_type=IMMouseOverMove; static_assert(__builtin_offsetof(lc_type, offset)==112, "Check IM_MOUSE_OVER_MOVE_OFFSET offset"); } }
namespace { namespace check_IM_ELEMENT_BORDER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, border)==357, "Check IM_ELEMENT_BORDER offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SHOW_BORDER_ORIGINAL_BORDER_STATE { using lc_type=IMMouseOverShowBorder; static_assert(__builtin_offsetof(lc_type, originalBorderState)==12, "Check IM_MOUSE_OVER_SHOW_BORDER_ORIGINAL_BORDER_STATE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_COLOR_SPEED { using lc_type=IMMouseOverPulseColor; static_assert(__builtin_offsetof(lc_type, speed)==72, "Check IM_MOUSE_OVER_PULSE_COLOR_SPEED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS { using lc_type=IMMouseOverPulseColor; static_assert(__builtin_offsetof(lc_type, midPoints)==12, "Check IM_MOUSE_OVER_PULSE_COLOR_MID_POINTS offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES { using lc_type=IMMouseOverPulseColor; static_assert(__builtin_offsetof(lc_type, differences)==28, "Check IM_MOUSE_OVER_PULSE_COLOR_DIFFERENCES offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_COLOR_ORIGINAL_COLOR { using lc_type=IMMouseOverPulseColor; static_assert(__builtin_offsetof(lc_type, originalColor)==44, "Check IM_MOUSE_OVER_PULSE_COLOR_ORIGINAL_COLOR offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME { using lc_type=IMMouseOverPulseColor; static_assert(__builtin_offsetof(lc_type, elapsedTime)==64, "Check IM_MOUSE_OVER_PULSE_COLOR_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_SPEED { using lc_type=IMMouseOverPulseBorder; static_assert(__builtin_offsetof(lc_type, speed)==72, "Check IM_MOUSE_OVER_PULSE_BORDER_SPEED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS { using lc_type=IMMouseOverPulseBorder; static_assert(__builtin_offsetof(lc_type, midPoints)==12, "Check IM_MOUSE_OVER_PULSE_BORDER_MID_POINTS offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES { using lc_type=IMMouseOverPulseBorder; static_assert(__builtin_offsetof(lc_type, differences)==28, "Check IM_MOUSE_OVER_PULSE_BORDER_DIFFERENCES offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ORIGINAL_COLOR { using lc_type=IMMouseOverPulseBorder; static_assert(__builtin_offsetof(lc_type, originalColor)==44, "Check IM_MOUSE_OVER_PULSE_BORDER_ORIGINAL_COLOR offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME { using lc_type=IMMouseOverPulseBorder; static_assert(__builtin_offsetof(lc_type, elapsedTime)==64, "Check IM_MOUSE_OVER_PULSE_BORDER_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ALPHA_SPEED { using lc_type=IMMouseOverPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, speed)==24, "Check IM_MOUSE_OVER_PULSE_BORDER_ALPHA_SPEED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ALPHA_MID_POINT { using lc_type=IMMouseOverPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, midPoint)==12, "Check IM_MOUSE_OVER_PULSE_BORDER_ALPHA_MID_POINT offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ALPHA_DIFFERENCE { using lc_type=IMMouseOverPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, difference)==16, "Check IM_MOUSE_OVER_PULSE_BORDER_ALPHA_DIFFERENCE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ORIGINAL_ALPHA { using lc_type=IMMouseOverPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, originalAlpha)==20, "Check IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ORIGINAL_ALPHA offset"); } }
namespace { namespace check_IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME { using lc_type=IMMouseOverPulseBorderAlpha; static_assert(__builtin_offsetof(lc_type, elapsedTime)==32, "Check IM_MOUSE_OVER_PULSE_BORDER_ALPHA_ELAPSED_TIME offset"); } }
namespace { namespace check_IM_MOUSE_OVER_FADE_IN_ELAPSED { using lc_type=IMMouseOverFadeIn; static_assert(__builtin_offsetof(lc_type, elapsed)==32, "Check IM_MOUSE_OVER_FADE_IN_ELAPSED offset"); } }
namespace { namespace check_IM_MOUSE_OVER_FADE_IN_TARGET_ALPHA { using lc_type=IMMouseOverFadeIn; static_assert(__builtin_offsetof(lc_type, targetAlpha)==48, "Check IM_MOUSE_OVER_FADE_IN_TARGET_ALPHA offset"); } }
namespace { namespace check_IM_MOUSE_OVER_FADE_IN_TWEEN_TYPE { using lc_type=IMMouseOverFadeIn; static_assert(__builtin_offsetof(lc_type, tweenType)==24, "Check IM_MOUSE_OVER_FADE_IN_TWEEN_TYPE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_FADE_IN_TWEENER { using lc_type=IMMouseOverFadeIn; static_assert(__builtin_offsetof(lc_type, tweener)==16, "Check IM_MOUSE_OVER_FADE_IN_TWEENER offset"); } }
namespace { namespace check_IM_MOUSE_OVER_FADE_IN_TARGET_TIME { using lc_type=IMMouseOverFadeIn; static_assert(__builtin_offsetof(lc_type, targetTime)==40, "Check IM_MOUSE_OVER_FADE_IN_TARGET_TIME offset"); } }
namespace { namespace check_IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE { using lc_type=IMFixedMessageOnMouseOver; static_assert(__builtin_offsetof(lc_type, enterMessage)==16, "Check IM_FIXED_MESSAGE_ON_MOUSE_OVER_ENTER_MESSAGE offset"); } }
namespace { namespace check_IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE { using lc_type=IMFixedMessageOnMouseOver; static_assert(__builtin_offsetof(lc_type, overMessage)==24, "Check IM_FIXED_MESSAGE_ON_MOUSE_OVER_OVER_MESSAGE offset"); } }
namespace { namespace check_IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE { using lc_type=IMFixedMessageOnMouseOver; static_assert(__builtin_offsetof(lc_type, leaveMessage)==32, "Check IM_FIXED_MESSAGE_ON_MOUSE_OVER_LEAVE_MESSAGE offset"); } }
namespace { namespace check_IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE { using lc_type=IMFixedMessageOnClick; static_assert(__builtin_offsetof(lc_type, theMessage)==16, "Check IM_FIXED_MESSAGE_ON_CLICK_THE_MESSAGE offset"); } }
namespace { namespace check_IM_MOUSE_OVER_SOUND_AUDIO_FILE { using lc_type=IMMouseOverSound; static_assert(__builtin_offsetof(lc_type, audioFile)==16, "Check IM_MOUSE_OVER_SOUND_AUDIO_FILE offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_FLAGS { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==148, "Check SOUND_GROUP_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_IM_SOUND_ON_CLICK_AUDIO_FILE { using lc_type=IMSoundOnClick; static_assert(__builtin_offsetof(lc_type, audioFile)==16, "Check IM_SOUND_ON_CLICK_AUDIO_FILE offset"); } }
namespace { namespace check_IM_FUNC_ON_CLICK_FUNC { using lc_type=IMFuncOnClick; static_assert(__builtin_offsetof(lc_type, func)==16, "Check IM_FUNC_ON_CLICK_FUNC offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_element_clear_color_effect, IMElement, &IMElement::clearColorEffect, LichField::none);
LICH_SLOT(widget, im_element_clear_effect_alpha, IMElement, &IMElement::clearEffectAlpha, LichField::none);
LICH_SLOT(widget, im_element_get_alpha, IMElement, &IMElement::getAlpha, LichField::scalar);
LICH_SLOT(widget, im_element_get_border_alpha, IMElement, &IMElement::getBorderAlpha, LichField::scalar);
LICH_SLOT(widget, im_element_get_size_x, IMElement, &IMElement::getSizeX, LichField::scalar);
LICH_SLOT(widget, im_element_get_size_y, IMElement, &IMElement::getSizeY, LichField::scalar);
LICH_SLOT(widget, im_element_send_message, IMElement, &IMElement::sendMessage, LichField::none, LichField::address);
LICH_SLOT(widget, im_element_set_border_alpha, IMElement, &IMElement::setBorderAlpha, LichField::none, LichField::scalar);
LICH_SLOT(widget, im_element_set_effect_alpha, IMElement, &IMElement::setEffectAlpha, LichField::none, LichField::scalar);
LICH_SLOT(widget, im_element_set_size_x, IMElement, &IMElement::setSizeX, LichField::none, LichField::scalar);
LICH_SLOT(widget, im_element_set_size_y, IMElement, &IMElement::setSizeY, LichField::none, LichField::scalar);
LICH_SLOT(widget, im_element_show_border, IMElement, &IMElement::showBorder, LichField::none, LichField::flag);
LICH_SLOT(widget, im_tween_compute, IMTween, &IMTween::compute, LichField::scalar, LichField::scalar, LichField::scalar, LichField::scalar, LichField::scalar);
LICH_SLOT(widget, im_mouse_click_behavior_clone, IMMouseClickBehavior, &IMMouseClickBehavior::clone, LichField::address);
