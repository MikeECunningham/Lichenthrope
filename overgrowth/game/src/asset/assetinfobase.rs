//! Asset/assetinfobase from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetinfobase.cpp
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

use super::assetbase as base;
pub(crate) unsafe extern "C" fn no_paths(_: crate::Ptr, _: crate::Ptr) {}
crate::class::derived_class!("9AssetInfo","5Asset";
    base::loaded,base::valid,base::name,std::ptr::null::<()>(),std::ptr::null::<()>(),
    lichenthrope_storage::abstract_method,base::loaded,base::loaded,no_paths
);
base::base_lifetime!("9AssetInfo");
