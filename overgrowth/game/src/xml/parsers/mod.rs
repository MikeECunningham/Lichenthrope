pub(crate) mod activemodsparser;
pub(crate) mod assetloadwarningparser;
pub(crate) mod assetmanifestparser;
pub(crate) mod jobxmlparser;
pub(crate) mod levelassetspreloadparser;
pub(crate) mod levelxmlparser;
pub(crate) mod manifestparser;
pub(crate) mod musicxmlparser;

// ABI for the abstract interface exposed to asset readers. Every concrete
// parser defines its own three slots in the same order as XMLParserBase.
mod base {
    crate::class::root_class!("13XMLParserBase";lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);
}
