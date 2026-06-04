use cloudsend_client::auth::{TokenStore, Tokens};

/// A simple in-memory [`TokenStore`].
///
/// It holds whatever tokens the client obtains during a session (login /
/// refresh). Persisting them across runs is a separate concern handled by the
/// caller once setup succeeds.
pub struct MemoryTokenStore {
    tokens: Tokens,
}

impl Default for MemoryTokenStore {
    fn default() -> Self {
        Self {
            tokens: Tokens {
                access: String::new(),
                refresh: String::new(),
            },
        }
    }
}

impl TokenStore for MemoryTokenStore {
    fn get_tokens(&self) -> &Tokens {
        &self.tokens
    }

    fn update(&mut self, new_tokens: &Tokens) -> eyre::Result<()> {
        self.tokens = new_tokens.clone();
        Ok(())
    }
}
