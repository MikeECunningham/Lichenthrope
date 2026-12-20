// ABI storage, native library calls and class dispatch for Utility/waveform_obj_serializer.
// Game logic lives in ../src/utility/waveform_obj_serializer.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: waveform_obj_serializer.cpp
//      Developer: Wolfire Games LLC
//    Description:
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
#include "waveform_obj_serializer.h"

#include <fstream>

using std::endl;
using std::ofstream;
