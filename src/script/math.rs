//! Script reals share the physics lattice. All intermediates are integers,
//! including square root, vector normalization and mixed scalar products.
use super::*;
use crate::model::{M, V};

const UNIT: i128 = M as i128;

#[derive(Clone, Copy)]
pub(super) enum Value {
    Number(i64),
    Fixed(i32),
    Vector([i32; 3]),
}

fn checked(n: i128) -> Result<i32> {
    i32::try_from(n).map_err(|_| "fixed-point overflow".into())
}
fn fixed(n: i128) -> Result<Value> {
    checked(n).map(Value::Fixed)
}
fn vector(values: [i128; 3]) -> Result<Value> {
    let [x, y, z] = values;
    Ok(Value::Vector([checked(x)?, checked(y)?, checked(z)?]))
}

impl Value {
    pub(super) fn from_vector(v: V) -> Self {
        Self::Vector([v.x, v.y, v.z])
    }
    pub(super) fn real(self) -> Result<i32> {
        match self {
            Self::Fixed(n) => Ok(n),
            Self::Number(n) => checked(i128::from(n) * UNIT),
            Self::Vector(_) => Err("expected a scalar".into()),
        }
    }
    pub(super) fn integer(self) -> Result<i64> {
        match self {
            Self::Fixed(n) => Ok(i64::from(n / M)),
            Self::Number(n) => Ok(n),
            Self::Vector(_) => Err("expected a scalar".into()),
        }
    }
    pub(super) fn components(self) -> Result<[i32; 3]> {
        if let Self::Vector(v) = self {
            Ok(v)
        } else {
            Err("expected vec3".into())
        }
    }
    pub(super) fn cast(self, ty: Ty) -> Result<Self> {
        match ty {
            Ty::Fixed => self.real().map(Self::Fixed),
            Ty::Int | Ty::Uint => ty.checked(self.integer()?).map(Self::Number),
            _ => Err("invalid scalar cast".into()),
        }
    }
    pub(super) fn neg(self) -> Result<Value> {
        match self {
            Self::Number(n) => Ty::Int.checked(-n).map(Self::Number),
            Self::Fixed(n) => fixed(-i128::from(n)),
            Self::Vector(v) => vector(v.map(|n| -i128::from(n))),
        }
    }
    fn splat(self) -> Result<[i128; 3]> {
        if let Self::Vector(v) = self {
            Ok(v.map(i128::from))
        } else {
            Ok([i128::from(self.real()?); 3])
        }
    }
}

impl Bin {
    pub(super) fn kind(self, l: Ty, r: Ty) -> Result<Ty> {
        use Bin::*;
        let vl = l == Ty::Vec3;
        let vr = r == Ty::Vec3;
        if vl || vr {
            if matches!(l, Ty::Bool) || matches!(r, Ty::Bool) {
                return Err("expected numeric operands".into());
            }
            return match self {
                Times => Ok(Ty::Vec3),
                Divide if vl => Ok(Ty::Vec3),
                Plus | Minus | Eq | Ne if vl && vr => Ok(Ty::Vec3),
                _ => Err("unsupported vec3 operator".into()),
            };
        }
        l.promote(r)
    }
    pub(super) fn binary(self, kind: Ty, left: Value, right: Value) -> Result<Value> {
        use Bin::*;
        if kind != Ty::Fixed && kind != Ty::Vec3 {
            return self
                .apply(kind, left.integer()?, right.integer()?)
                .map(Value::Number);
        }
        let l = left.splat()?;
        let r = right.splat()?;
        if matches!(self, Eq | Ne | Lt | Le | Gt | Ge) {
            let test = match self {
                Eq => l == r,
                Ne => l != r,
                Lt => l < r,
                Le => l <= r,
                Gt => l > r,
                Ge => l >= r,
                _ => unreachable!(),
            };
            return Ok(Value::Number(test.into()));
        }
        let mut values = [0; 3];
        for i in 0..3 {
            let (a, b) = (l[i], r[i]);
            values[i] = match self {
                Plus => a + b,
                Minus => a - b,
                Times => a * b / UNIT,
                Divide if b != 0 => a * UNIT / b,
                Mod if b != 0 => a % b,
                _ => return Err("invalid arithmetic or division by zero".into()),
            };
        }
        if kind == Ty::Fixed {
            fixed(values[0])
        } else {
            vector(values)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Math {
    Vec,
    Splat,
    Dot,
    Cross,
    Length,
    LengthSquared,
    Distance,
    DistanceSquared,
    Normalize,
    Abs,
    Sqrt,
    Floor,
    Ceil,
    Min,
    Max,
    Clamp,
    Mix,
    MixVec,
    RangedRandom,
    Pow,
    Sin,
    Cos,
    Asin,
    Acos,
    Atan,
    Atan2,
}

impl Math {
    pub(super) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "dot" => Self::Dot,
            "cross" => Self::Cross,
            "length" => Self::Length,
            "length_squared" => Self::LengthSquared,
            "distance" => Self::Distance,
            "distance_squared" => Self::DistanceSquared,
            "normalize" => Self::Normalize,
            "abs" => Self::Abs,
            "sqrt" => Self::Sqrt,
            "floor" => Self::Floor,
            "ceil" => Self::Ceil,
            "min" => Self::Min,
            "max" => Self::Max,
            "clamp" => Self::Clamp,
            "mix" => Self::Mix,
            "RangedRandomFloat" => Self::RangedRandom,
            "pow" => Self::Pow,
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "asin" => Self::Asin,
            "acos" => Self::Acos,
            "atan" => Self::Atan,
            "atan2" => Self::Atan2,
            _ => return None,
        })
    }
    pub(super) fn signature(self) -> (&'static [Ty], Ty) {
        use Math::*;
        use Ty::*;
        match self {
            Vec => (&[Fixed, Fixed, Fixed], Vec3),
            Splat => (&[Fixed], Vec3),
            Dot | Distance | DistanceSquared => (&[Vec3, Vec3], Fixed),
            Cross => (&[Vec3, Vec3], Vec3),
            Length | LengthSquared => (&[Vec3], Fixed),
            Normalize => (&[Vec3], Vec3),
            Abs | Sqrt | Floor | Ceil | Sin | Cos | Asin | Acos | Atan => (&[Fixed], Fixed),
            Min | Max | RangedRandom | Pow | Atan2 => (&[Fixed, Fixed], Fixed),
            MixVec => (&[Vec3, Vec3, Fixed], Vec3),
            Clamp | Mix => (&[Fixed, Fixed, Fixed], Fixed),
        }
    }
    pub(super) fn eval(self, args: &[Value], random: impl FnOnce() -> u64) -> Result<Value> {
        use Math::*;
        let scalar = |i: usize| args[i].real().map(i128::from);
        let vec = |i: usize| args[i].components().map(|v| v.map(i128::from));
        let dot = |a: [i128; 3], b: [i128; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        match self {
            Vec => vector([scalar(0)?, scalar(1)?, scalar(2)?]),
            Splat => vector([scalar(0)?; 3]),
            Dot => fixed(dot(vec(0)?, vec(1)?) / UNIT),
            Cross => {
                let a = vec(0)?;
                let b = vec(1)?;
                let part = |i: usize, j: usize| (a[i] * b[j] - a[j] * b[i]) / UNIT;
                vector([part(1, 2), part(2, 0), part(0, 1)])
            }
            Length | LengthSquared | Distance | DistanceSquared | Normalize => {
                let mut v = vec(0)?;
                if matches!(self, Distance | DistanceSquared) {
                    let b = vec(1)?;
                    v = std::array::from_fn(|i| v[i] - b[i]);
                }
                let d2 = dot(v, v);
                if matches!(self, LengthSquared | DistanceSquared) {
                    return fixed(d2 / UNIT);
                }
                let d = d2.isqrt();
                if self == Normalize {
                    if d == 0 {
                        return vector([0; 3]);
                    }
                    return vector(v.map(|x| x * UNIT / d));
                }
                fixed(d)
            }
            Abs => fixed(scalar(0)?.abs()),
            Sqrt => fixed(
                (scalar(0)? * UNIT)
                    .checked_isqrt()
                    .ok_or("negative square root")?,
            ),
            Floor => fixed(scalar(0)?.div_euclid(UNIT) * UNIT),
            Ceil => fixed(-(-scalar(0)?).div_euclid(UNIT) * UNIT),
            Min => fixed(scalar(0)?.min(scalar(1)?)),
            Max => fixed(scalar(0)?.max(scalar(1)?)),
            Clamp => {
                let (n, lo, hi) = (scalar(0)?, scalar(1)?, scalar(2)?);
                if lo > hi {
                    return Err("inverted clamp limits".into());
                }
                fixed(n.clamp(lo, hi))
            }
            Mix => fixed(scalar(0)? + (scalar(1)? - scalar(0)?) * scalar(2)? / UNIT),
            MixVec => {
                let (a, b, n) = (vec(0)?, vec(1)?, scalar(2)?);
                vector(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * n / UNIT))
            }
            RangedRandom => {
                let (a, b) = (scalar(0)?, scalar(1)?);
                fixed(a + (b - a) * i128::from(random()) / i128::from(u64::MAX))
            }
            Pow => power(scalar(0)?, scalar(1)?),
            Sin | Cos => {
                let (x, y) = rotate(scalar(0)? * Q / UNIT);
                quantize(if self == Sin { y } else { x })
            }
            Atan => quantize(angle(scalar(0)?, UNIT)),
            Atan2 => quantize(angle(scalar(0)?, scalar(1)?)),
            Asin | Acos => {
                let n = scalar(0)? * Q / UNIT;
                let leg = (Q * Q - n * n)
                    .checked_isqrt()
                    .ok_or("inverse trig outside [-1, 1]")?;
                quantize(if self == Asin {
                    angle(n, leg)
                } else {
                    angle(leg, n)
                })
            }
        }
    }
}

// Use 42 fractional bits internally so repeated square roots and angle
// reduction at large coordinates keep enough precision on the script grid.
const Q: i128 = 1 << 42;
const PI: i128 = 13_816_870_609_431;
fn quantize(x: i128) -> Result<Value> {
    fixed((x * UNIT + x.signum() * (Q / 2)) / Q)
}
fn power(base: i128, exp: i128) -> Result<Value> {
    if exp == 0 {
        return fixed(UNIT);
    }
    if base == 0 && exp < 0 {
        return Err("zero raised to a negative power".into());
    }
    if base < 0 && exp % UNIT != 0 {
        return Err("fractional power of a negative number".into());
    }
    let mut v = if exp < 0 {
        UNIT * Q / base.abs()
    } else {
        base.abs() * Q / UNIT
    };
    let sign = if base < 0 && (exp / UNIT) % 2 != 0 {
        -1
    } else {
        1
    };
    let mut result = Q;
    let mut root = v;
    let mut bit = UNIT / 2;
    while bit > 0 {
        root = (root * Q).isqrt();
        if exp.abs() & bit != 0 {
            result = result * root / Q
        }
        bit /= 2;
    }
    // Repeated squaring costs at most 20 steps on a signed 20.12 input.
    // Once a factor exceeds the largest magnitude, all remaining factors
    // are at least one. Stop before a subsequent product can overflow.
    let limit = Q * (1 << 19);
    let mut whole = exp.abs() / UNIT;
    while whole != 0 {
        if v > limit {
            return Err("fixed-point overflow".into());
        }
        if whole & 1 != 0 {
            result = result * v / Q;
            if result > limit {
                return Err("fixed-point overflow".into());
            }
        }
        v = v * v / Q;
        whole /= 2;
    }
    quantize(sign * result)
}

// Circular CORDIC angles round(atan(2^-i)*2^42). After i=13 the rounded
// angle is exactly 2^(42-i). No host libm calls enter compiled code.
fn steps() -> impl Iterator<Item = (u32, i128)> {
    const FIRST: [i128; 14] = [
        3454217652358,
        2039143749148,
        1077427554660,
        546919049905,
        274520829530,
        137394240425,
        68713885150,
        34359039343,
        17179781803,
        8589923669,
        4294965931,
        2147483477,
        1073741803,
        536870909,
    ];
    (0..25).map(|i| (i, FIRST.get(i as usize).copied().unwrap_or(Q >> i)))
}

fn rotate(radians: i128) -> (i128, i128) {
    let mut z = (radians + PI).rem_euclid(PI * 2) - PI;
    // Inverse gain for 25 rotations.
    let (mut x, mut y) = (2_670_726_652_173i128, 0i128);
    if z.abs() > PI / 2 {
        x = -x;
        z -= z.signum() * PI;
    }
    for (i, delta) in steps() {
        let d = if z >= 0 { 1 } else { -1 };
        (x, y, z) = (x - d * (y >> i), y + d * (x >> i), z - d * delta);
    }
    (x, y)
}

fn angle(y: i128, x: i128) -> i128 {
    let mut z = 0;
    let (mut x, mut y) = (x * Q, y * Q);
    if x < 0 {
        z = if y < 0 { -PI } else { PI };
        (x, y) = (-x, -y);
    }
    for (i, delta) in steps() {
        if y == 0 {
            break;
        }
        let d = y.signum();
        (x, y, z) = (x + d * (y >> i), y - d * (x >> i), z + d * delta);
    }
    z
}
