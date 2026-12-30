//! Same module graph for the live physics layer and the standalone native
//! comparison driver. Only the standalone driver needs C++ symbols.
//! The game calls Rust functions and uses the in-process virtual tables.

#[macro_use]
#[path = "bullet_abi.rs"]
mod bullet_abi;
#[path = "abi_bool.rs"]
pub mod abi_bool;
#[path = "bullet_array.rs"]
mod bullet_array;
#[path = "bullet_callbacks.rs"]
mod bullet_callbacks;
#[cfg(not(feature = "game"))]
#[path = "bullet_clock.rs"]
mod bullet_clock;
#[path = "bullet_memory.rs"]
mod bullet_memory;
#[path = "bullet_tuning.rs"]
mod tuning;
#[path = "bullet_world.rs"]
mod bullet_world;
#[path = "casts.rs"]
mod casts;
#[cfg(feature = "game")]
#[path = "physics_checkpoint.rs"]
pub mod checkpoint;
#[path = "clipping.rs"]
mod clipping;
#[path = "collision.rs"]
pub mod collision;
#[path = "collision_world.rs"]
mod collision_world;
#[path = "compound.rs"]
mod compound;
#[path = "cone_twist.rs"]
mod cone_twist;
#[path = "contacts.rs"]
pub mod contacts;
#[path = "contacts_joints.rs"]
mod contacts_joints;
#[path = "convex_pair.rs"]
mod convex_pair;
#[path = "dbvt.rs"]
pub(crate) mod dbvt;
#[path = "dispatcher.rs"]
mod dispatcher;
#[path = "dynamics.rs"]
mod dynamics;
#[path = "edges.rs"]
mod edges;
#[path = "epa.rs"]
mod epa;
#[cfg(feature = "game")]
#[path = "game_physics.rs"]
pub mod game;
#[path = "geometry.rs"]
mod geometry;
#[path = "gimpact.rs"]
mod gimpact;
#[path = "gimpact_bvh.rs"]
mod gimpact_bvh;
#[path = "gimpact_shape.rs"]
mod gimpact_shape;
#[path = "gimpact_triangle.rs"]
mod gimpact_triangle;
#[path = "gjk.rs"]
mod gjk;
#[path = "heightfield.rs"]
mod heightfield;
#[path = "hull_computer.rs"]
mod hull_computer;
#[path = "hulls.rs"]
mod hulls;
#[path = "impulse.rs"]
mod impulse;
#[path = "islands.rs"]
mod islands;
#[path = "joints.rs"]
mod joints;
#[path = "manifold.rs"]
mod manifold;
#[path = "mesh_bvh.rs"]
mod mesh_bvh;
#[path = "minkowski.rs"]
mod minkowski;
#[path = "pair_cache.rs"]
mod pair_cache;
#[path = "polyhedron.rs"]
mod polyhedron;
#[path = "scalar.rs"]
pub mod scalar;
#[path = "sdf.rs"]
mod sdf;
#[path = "shapes.rs"]
mod shapes;
#[path = "simple_pairs.rs"]
mod simple_pairs;
#[path = "world_runtime.rs"]
mod world_runtime;

#[path = "bullet_shared.rs"]
mod bullet_shared;
pub use bullet_shared::Floating;

#[cfg(feature = "game")]
#[path = "jobs.rs"]
pub mod jobs;
#[cfg_attr(feature = "game", path = "bullet_jobs.rs")]
#[cfg_attr(not(feature = "game"), path = "bullet_threads.rs")]
mod bullet_threads;
#[cfg(feature = "game")]
pub use bullet_threads::{claim_main_thread, install_worker_pool, thread_count, worker_pool_installed};
