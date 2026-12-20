# FidelityFX Super Resolution 3.1.4

These are the AMD GPUOpen GLSL passes and shared GPU includes from
[FidelityFX SDK v1.1.4](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/tree/c6efa6bf7f2027b3ec94f28578bb5965eabb9e55/sdk).
The MIT notice is in each shader and in `overgrowth/FIDELITYFX-LICENSE.txt`.

Only files involved in the eight upscaling passes are included. The GPU includes
have shorter names and GLSL extensions. The two unused CPU and HLSL includes
are disabled. The output is explicitly RGBA16F, matching the engine target.
The Rust shader loader expands local includes before compilation. The SDK
host library, platform DLLs, frame generation and SDK tooling are not used.

Luma history uses RGBA16F as specified by the upstream host resource
description. The optional lookup table binding is omitted because both
selected Lanczos paths evaluate the kernel without sampling that table.
