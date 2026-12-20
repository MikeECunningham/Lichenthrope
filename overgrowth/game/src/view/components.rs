//! Inline math values shared by engine operations and the script ABI.
use crate::Ptr;

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Components<const N: usize>(pub(crate) [f32; N]);
impl<const N: usize> Components<N> {
    #[inline]
    pub(crate) unsafe fn load(p: Ptr) -> Self {
        unsafe { p.cast::<Self>().read_unaligned() }
    }
    #[inline]
    pub(crate) unsafe fn store(self, p: Ptr) -> Ptr {
        unsafe { p.cast::<Self>().write_unaligned(self) }
        p
    }
    #[inline]
    pub(crate) fn splat(x: f32) -> Self {
        Self([x; N])
    }
    #[inline]
    pub(crate) fn zip(self, rhs: Self, op: impl Fn(f32, f32) -> f32) -> Self {
        // A vec4 carries its left-hand W coordinate through spatial operations.
        Self(std::array::from_fn(|i| {
            if i < 3 {
                op(self.0[i], rhs.0[i])
            } else {
                self.0[i]
            }
        }))
    }
    #[inline]
    pub(crate) fn dot(self, rhs: Self) -> f32 {
        let mut result = self.0[0] * rhs.0[0];
        for i in 1..N.min(3) {
            result += self.0[i] * rhs.0[i]
        }
        result
    }
    #[inline]
    pub(crate) fn length_squared(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    pub(crate) fn add(self, other: Self) -> Self {
        self.zip(other, |a, b| a + b)
    }
    #[inline]
    pub(crate) fn sub(self, other: Self) -> Self {
        self.zip(other, |a, b| a - b)
    }
    #[inline]
    pub(crate) fn mul(self, other: Self) -> Self {
        self.zip(other, |a, b| a * b)
    }
    #[inline]
    pub(crate) fn div(self, other: Self) -> Self {
        self.zip(other, |a, b| a / b)
    }
}
impl Components<3> {
    #[inline]
    pub(crate) fn cross(self, rhs: Self) -> Self {
        let [x, y, z] = self.0;
        let [a, b, c] = rhs.0;
        Self([y * c - z * b, z * a - x * c, x * b - y * a])
    }
    #[inline]
    pub(crate) fn xz_length_squared(self) -> f32 {
        self.0[0] * self.0[0] + self.0[2] * self.0[2]
    }
}

impl Components<4> {
    pub(crate) fn xyz(self) -> Components<3> {
        let [x, y, z, _] = self.0;
        Components([x, y, z])
    }
}
