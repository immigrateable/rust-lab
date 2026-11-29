//! Prove 4.6 (variant b)

use serde_json::Value;

/// Ensures `content_security_policy.extension_pages` has `'wasm-unsafe-eval'` in its
/// `script-src` directive. Missing policy: `script-src 'self' 'wasm-unsafe-eval'; object-src 'self'`.
/// Existing policy: add `'wasm-unsafe-eval'` to the end of its script-src directive (or add a
/// `script-src 'self' 'wasm-unsafe-eval'` directive when there is none), once.
pub fn allow_wasm(manifest: &mut Value) {
    todo!("{manifest}")
}
