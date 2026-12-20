//! Save and hash the exact script-visible publications at the restored tick.
//! Validating and exchanging them is handled by the same registry as live play.
use lichenthrope_game::mod_store;
pub(crate) fn checkpoint(
    a: &mut crate::chronicle::checkpoint::Archive,
) -> Result<(), &'static str> {
    let loading = a.loading();
    mod_store::checkpoint(loading, |values| {
        a.value(values)?;
        // Game scripts use a reader that accepts trailing tokens. A recording
        // carries one complete compact JSON object per provider.
        if loading
            && values
                .values()
                .any(|v| !matches!(serde_json::from_slice(v), Ok(serde_json::Value::Object(_))))
        {
            return Err("invalid checkpoint mod payload");
        }
        Ok(())
    })
}

pub(crate) fn fingerprint() -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    mod_store::visit_publications(|field| {
        h.update(&(field.len() as u64).to_le_bytes());
        h.update(field);
    });
    *h.finalize().as_bytes()
}
