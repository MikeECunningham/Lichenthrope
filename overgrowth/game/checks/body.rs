//! Invoke production functions directly. The oracle is built from the
//! btRigidBody, btTransform and btCollisionObject headers.
use lichenthrope_physics::physics::game::*;
type P = *mut u8;

#[unsafe(no_mangle)]
unsafe extern "C" fn make(dst: P, shape: P, inertia: P) -> P {
    unsafe {
        construction_info(dst, 3.5, std::ptr::null_mut(), shape, inertia);
        new_body(dst)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn destroy(body: P) {
    unsafe {
        delete(body);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn change_shape(body: P, shape: P) {
    unsafe {
        set_shape(body, shape);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn step(
    body: P,
    q: P,
    position: P,
    v: P,
    angular_velocity: P,
    gl: P,
    out: P,
    inv: P,
    col: P,
    i: i32,
) -> i32 {
    unsafe {
        let current = world(body);
        transform(current, q, position);
        set_world(body, current);
        get_rotation(out, current);
        let m = basis(current);
        matrix_inverse(inv, m);
        column(col, inv, i % 3);
        // The native caller may pass a member as the source of its own
        // setter, or overwrite a previously uninitialized transform.
        set_origin(current, origin(current));
        set_rotation(current, q);
        let mut previous = std::mem::MaybeUninit::<[f32; 16]>::uninit();
        from_gl(previous.as_mut_ptr().cast(), gl);
        set_previous(body, previous.as_mut_ptr().cast());
        set_linear(body, v);
        set_angular(body, angular_velocity);
        set_angular(body, angular(body));
        force(body, linear(body), origin(current));
        torque(body, angular(body));
        wake(body, i % 3 != 0);
        set_radius(body, 1. / 11.);
        set_motion_limit(body, 0.23);
        set_friction(body, 0.4);
        set_restitution(body, 0.75);
        sleeping_thresholds(body, 0.6, 0.9);
        set_flags(body, flags(body) | 8);
        set_user(body, col);
        assert_eq!(user(body), col);
        assert_eq!(inverse_mass(body), 1. / 3.5);
        assert_eq!((friction(body), restitution(body)), (0.4, 0.75));
        activation(body)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fill(array: P, sample: P, stride: i32) -> P {
    unsafe fn insert<const N: usize>(array: P, value: P) -> P {
        unsafe {
            array_push::<N>(array, value);
            let n = array_len(array);
            array_at::<N>(array, n - 1)
        }
    }
    unsafe {
        match stride {
            16 => insert::<16>(array, sample),
            32 => insert::<32>(array, sample),
            40 => insert::<40>(array, sample),
            _ => std::process::abort(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn check_contact(
    dispatcher: P,
    m: P,
    a: P,
    b: P,
    i: i32,
    point: P,
    left: P,
    right: P,
) {
    unsafe {
        assert_eq!(manifold_count(dispatcher), 1);
        assert_eq!(manifold(dispatcher, 0), m);
        assert_eq!((body_a(m), body_b(m)), (a, b));
        assert!((1..=4).contains(&count(m)));
        assert_eq!(contact(m, i), point);
        assert_eq!(contact_a(point), left);
        assert_eq!(contact_b(point), right);
        assert_eq!(distance(point), -0.001);
        assert_eq!(impulse(point), (i + 1) as f32);
        assert_eq!(life(point), 93 - i);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn configure_scene(
    scene: P,
    pool: P,
    gravity: P,
    dispatch: P,
    broad: P,
    threads: i32,
    engine: P,
) {
    unsafe {
        assert_eq!(thread_count(pool), threads);
        assert_eq!(dispatcher(scene), dispatch);
        assert_eq!(broadphase(scene), broad);
        assert_eq!(solver(scene), engine);
        update_all(scene, false);
        set_gravity(scene, gravity);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn attach(scene: P, which: P, constraint: bool, add: bool) {
    unsafe {
        match (constraint, add) {
            (false, true) => add_body(scene, which, 1, -1),
            (false, false) => remove_body(scene, which),
            (true, true) => {
                add_joint(scene, which, true);
                assert_eq!(joint_count(scene), 1);
                assert_eq!(joint(scene, 0), which);
            }
            (true, false) => {
                remove_joint(scene, which);
                assert_eq!(joint_count(scene), 0);
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn advance(scene: P, start: P, end: P, cast: P, line: P, shape: P) -> i32 {
    unsafe {
        update_bounds(scene);
        ray(scene, origin(start), origin(end), line);
        assert!(ray_hit(line));
        sweep(scene, shape, start, end, cast);
        lichenthrope_physics::physics::game::step(scene, 1. / 120., 1, 1. / 120.)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn shutdown_world(scene: P) {
    unsafe {
        reset_pool(broadphase(scene), dispatcher(scene));
        reset_solver(solver(scene));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn make_joint(kind: i32, a: P, b: P, x: P, y: P, u: P, v: P, lo: P, hi: P) -> P {
    unsafe {
        match kind {
            0 => point_pair(a, b, origin(x), origin(y)),
            1 => {
                let p = hinge(a, b, origin(x), origin(y), u, v);
                hinge_limit(p, -0.38, 0.77);
                p
            }
            2 | 3 => {
                let p = if kind == 2 {
                    six_pair(a, b, x, y, true)
                } else {
                    six_anchor(a, x, false)
                };
                set_linear_min(p, lo);
                set_linear_max(p, hi);
                set_angular_min(p, lo);
                set_angular_max(p, hi);
                p
            }
            _ => {
                let p = point_anchor(b, origin(y));
                set_pivot_b(p, v);
                p
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn check_joint(
    p: P,
    tag: u32,
    a: P,
    b: P,
    x: P,
    y: P,
    motors: *const P,
    i: i32,
    v: P,
    lo: P,
    hi: P,
) {
    unsafe {
        assert_eq!(joint_kind(p), tag);
        assert_eq!(joint_a(p), a);
        assert_eq!(joint_b(p), b);
        if !motors.is_null() {
            assert_eq!(frame_a(p), x);
            assert_eq!(frame_b(p), y);
            assert_eq!(linear_motor(p), *motors);
            assert_eq!(angular_motor(p, i), *motors.add(1));
            axis(v, p, i);
            angular_min(p, lo);
            angular_max(p, hi);
        } else if !x.is_null() {
            assert_eq!(hinge_frame(p), x);
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn create_shapes(pos: P, radius: P, mesh: P, triangle: P, results: *mut P) {
    unsafe {
        let composite = new_multi_sphere(pos, radius, 4);
        let hull = new_hull();
        for i in 0..4 {
            let point = pos.add(16 * i);
            add_vertex(hull, point);
            let (points, count) = unscaled_hull_points(hull);
            assert_eq!(count as usize, i + 1);
            for j in 0..=i {
                assert_eq!(
                    points.add(j).cast::<[f32; 3]>().read(),
                    pos.add(16 * j).cast::<[f32; 3]>().read()
                );
            }
            let center = sphere_center(composite, i as i32);
            assert_eq!(
                center.cast::<[f32; 3]>().read(),
                point.cast::<[f32; 3]>().read()
            );
            if i < 3 {
                assert_eq!(
                    triangle_vertex(triangle, i as i32)
                        .cast::<[f32; 3]>()
                        .read(),
                    point.cast::<[f32; 3]>().read()
                );
            }
        }
        let bvh = triangle_mesh(mesh, true);
        let scaled = scaled_mesh(bvh, pos);
        assert_eq!(mesh_source(bvh), mesh);
        assert_eq!(mesh_child(scaled), bvh);
        let data = [
            new_box(pos),
            composite,
            new_sphere(0.7),
            new_plane(pos, -0.2),
            new_compound(),
            hull,
            convex_mesh(mesh),
            bvh,
            scaled,
        ];
        results.cast::<[P; 9]>().write(data);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sample_shape(src: P, vertices: *mut P, indices: *mut P) -> P {
    unsafe {
        let sampler = hull_sampler(src);
        assert!(sample_hull(sampler, 0.04));
        vertices.write(hull_vertices(sampler));
        indices.write(hull_indices(sampler));
        sampler
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn drop_sample(p: P) {
    unsafe {
        free_sampler(p);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn mix_rotation(out: P, a: P, b: P, t: f32) {
    unsafe {
        slerp(out, a, b, (&raw const t).cast_mut().cast());
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn make_scene(items: *mut P, multi: bool, threads: i32) {
    unsafe {
        let config = new_config();
        let broad = new_broadphase();
        let (dispatcher, solver, scene) = if multi {
            let d = parallel_dispatcher(config, 8);
            let pool = solver_pool(threads);
            (
                d,
                pool,
                parallel_world(d, broad, pool, std::ptr::null_mut(), config),
            )
        } else {
            let d = new_dispatcher(config);
            let solver = new_solver();
            (d, solver, new_world(d, broad, solver, config))
        };
        items
            .cast::<[P; 5]>()
            .write([config, broad, dispatcher, solver, scene]);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn make_motion(p: P) -> P {
    unsafe { new_motion(p) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn make_dynamic(indices: P, vertices: P, interface: *mut P) -> P {
    unsafe {
        let data = indexed_mesh(4, indices, 12, 4, vertices, 16);
        let shape = dynamic_mesh(data);
        update_mesh(shape);
        interface.write(data);
        shape
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn refit(shape: P) {
    unsafe {
        update_mesh(shape);
    }
}

#[unsafe(no_mangle)]
extern "C" fn edge_map() -> P {
    new_info_map()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn soft_config(p: P, grid: P, create: bool) {
    unsafe {
        if create {
            init_soft_info(p);
        }
        init_sparse_grid(grid);
    }
}
