//! Images/nv_image_dds from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: nv_image_dds.h
//      Developer: Wolfire Games LLC
//    Description: This is a file from an Nvidia image library, with some
//                 modification made by Wolfire.
//        License: Read below
//-----------------------------------------------------------------------------
//
// nvImageDDS.cpp - Image support class
//
// The nvImage class implements an interface for a multipurpose image
// object. This class is useful for loading and formating images
// for use as textures. The class supports dds, png, and hdr formats.
//
// This file implements the DDS specific functionality.
//
// Author: Evan Hart
// Email: sdkfeedback@nvidia.com
//
// Copyright (c) NVIDIA Corporation. All rights reserved.
////////////////////////////////////////////////////////////////////////////////


#[rustfmt::skip]
#[path = "bindings/nv_image_dds.rs"]
mod ffi;
