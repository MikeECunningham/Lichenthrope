"""Compile a production module for a stand-alone ABI comparison."""
import json
import os
from pathlib import Path
import subprocess

CHECKS = Path(__file__).resolve().parent


def staticlib(out, name):
    # Use the same allocation and type-info imports as the Rust VM probe.
    root = Path(out) / f"{name}-probe"
    root.mkdir()
    (root / "Cargo.toml").write_text(f"""
[workspace]
[package]
name = "{name}-probe"
version = "0.0.0"
edition = "2024"
[lib]
path = {json.dumps(str(CHECKS / (name + '.rs')))}
crate-type = ["staticlib"]
[lints.rust]
unexpected_cfgs = {{ level = "warn", check-cfg = ['cfg(session_mods_check)', 'cfg(lich_reference_abi)', 'cfg(lich_client)', 'cfg(lich_dispatch_fixture)', 'cfg(lich_addon_fixture)', 'cfg(lich_value_fixture)'] }}
[dependencies]
lichenthrope-storage = {{ path = {json.dumps(str(CHECKS.parents[1] / 'storage'))} }}
""")
    if name == "audio":
        with (root / "Cargo.toml").open("a") as manifest:
            print('smallvec = { version = "1.16", features = ["const_generics"] }', file=manifest)
    if name == "json":
        with (root / "Cargo.toml").open("a") as manifest:
            print('serde_json = "1"', file=manifest)
    # The SDK driver calls the public add-on methods by their native names.
    # Expose these only in this independent static library.
    command = ["cargo", "rustc", "--release", "--offline",
               "--target-dir", Path(out) / "objects"]
    if name == "audio":
        command += ["--", "--cfg", "lich_client"]
    if name == "array":
        command += ["--", "--cfg", "lich_addon_fixture"]
    if name == "values":
        command += ["--", "--cfg", "lich_value_fixture"]
    subprocess.run(command, cwd=root, check=True, env=dict(os.environ, RUSTFLAGS="--cfg lich_reference_abi"))
    return Path(out) / f"objects/release/lib{name}_probe.a"
