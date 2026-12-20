//! In a level, the Nth attachment record describes the Nth direct child
//! of the actor. Decorations on a plate are individual child objects.
use super::*;
use quick_xml::events::BytesStart;

const METAL_NAMES: &[&str] = &[
    "breastplate",
    "backplate",
    "helmet",
    "shoulder_a",
    "shoulder_b",
    "hip_plate",
    "lower_arm",
    "head_straps",
    "neck",
    "scale",
    "bag",
    "detail_straps",
    "detail_stud",
    "detail_strut",
    "detail_square_plate",
    "detail_rectangle_plate",
    "detail_rope_ball",
];
pub(super) const WOOD: &str = "large_wood_plate";

#[derive(Clone)]
pub(super) struct Piece {
    pub name: &'static str,
    pub color: [u8; 3],
    pub slot: usize,
    pub plate: Plate,
}

pub(super) fn anchor(e: &BytesStart<'_>) -> Option<Anchor> {
    let number = |k: &str| {
        campaign::attr(e, k)?
            .parse::<f32>()
            .ok()
            .filter(|x| x.is_finite())
    };
    let weight = number("num_connections")?;
    if weight <= 0. {
        return None;
    }
    let bone = campaign::attr(e, "bone_id")?
        .parse::<usize>()
        .ok()
        .filter(|i| *i < BASE)?;
    let mut cols = [0.; 16];
    for (index, v) in cols.iter_mut().enumerate() {
        *v = number(&format!("m{index}"))?;
    }
    let bind = Mat4::from_cols_array(&cols);
    (bind.w_axis.truncate().length() < 5. && (bind.determinant() - 1.).abs() < 0.1)
        .then_some(Anchor { bone, weight, bind })
}

pub(super) fn parse(e: &BytesStart<'_>, anchors: Vec<Anchor>, ratio: f32) -> Option<Piece> {
    let key = campaign::attr(e, "type_file")?.to_ascii_lowercase();
    let name = if let Some(part) = key
        .strip_prefix("data/objects/gear/dog_armor/dog_armor_")
        .and_then(|p| p.strip_suffix(".xml"))
    {
        *METAL_NAMES.iter().find(|&&n| n == part)?
    } else if key == "data/objects/gear/rabbit_gear/large_wood_plate.xml" {
        WOOD
    } else {
        return None;
    };
    let main = anchors
        .iter()
        .max_by(|a, b| a.weight.total_cmp(&b.weight))?;
    let p = main.bind.w_axis.truncate();
    let right = match main.bone {
        3..=15 | 38..=44 => 0,
        16..=28 | 45..=51 => 1,
        _ => usize::from(p.x < 0.),
    };
    let slot = match name {
        "breastplate" => 0,
        "backplate" | "bag" => 1,
        "helmet" | "head_straps" => 2,
        "lower_arm" => 3 + right,
        "shoulder_a" | "shoulder_b" => 5 + right,
        "hip_plate" => 7 + right,
        _ => match main.bone {
            8..=15 | 21..=28 => 3 + right,
            3..=7 | 16..=20 => 5 + right,
            30..=37 => 2,
            38..=51 => 7 + right,
            _ => usize::from(p.z < 0.),
        },
    };
    let number = |k: &str| {
        campaign::attr(e, k)?
            .parse::<f32>()
            .ok()
            .filter(|x| x.is_finite())
    };
    let color = ["color_r", "color_g", "color_b"]
        .map(|key| (number(key).unwrap_or(1.).clamp(0., 1.) * 255.).round() as u8);
    let mut anchors = anchors;
    let scale = vec3(number("s0")?, number("s1")?, number("s2")?) / ratio;
    for a in &mut anchors {
        a.bind.w_axis = (a.bind.w_axis.truncate() / ratio).extend(1.);
    }
    Some(Piece {
        name,
        color,
        slot,
        plate: Plate { scale, anchors },
    })
}

impl Piece {
    pub fn fit(&self, root: Transform, pose: &[Mat4]) -> Transform {
        let mut weight = 0.;
        let mut position = Vec3::ZERO;
        let mut rotation = Quat::IDENTITY;
        for a in &self.plate.anchors {
            let matrix = pose[a.bone] * a.bind;
            weight += a.weight;
            position += matrix.w_axis.truncate() * a.weight;
            rotation = rotation.slerp(Quat::from_mat4(&matrix).normalize(), a.weight / weight);
        }
        root.mul_transform(Transform {
            translation: position / weight,
            rotation,
            scale: self.plate.scale,
        })
    }
}
