//! Common SDK sequences. A nested container owns its elements but
//! does not own addresses stored as keys or pointer values.
use crate::view::{
    element::Ops,
    nodes::{Array, Int, Ordered, Pair, Text, Word, elements},
};
pub(crate) const TEXT_ID: Ops = elements::<Pair<Text, Int>>();
pub(crate) const ATLAS_KEY: Ops = elements::<Pair<Text, Word>>();
pub(crate) const MOD_LIST: Ops = elements::<Pair<Word, Array<8>>>();
pub(crate) const BODY_EXTRA: Ops = elements::<Pair<Word, crate::json::jsoncpp::Value>>();
pub(crate) const INDICES: Ops = elements::<Pair<Int, Array<4>>>();
pub(crate) const BYTES: Ops = elements::<Array<1>>();
pub(crate) const COUNTS: Ops = elements::<Array<4>>();
pub(crate) const POINTS: Ops = elements::<Array<12>>();
pub(crate) const EDGES: Ops = elements::<Ordered<Word>>();
pub(crate) const INDEX_SET: Ops = elements::<Ordered<Int>>();
pub(crate) const INDEX_MAP: Ops = elements::<Ordered<Int, Int>>();
pub(crate) const BY_ID: Ops = elements::<Ordered<Int, Text>>();
pub(crate) const BY_NAME: Ops = elements::<Ordered<Text, Int>>();
