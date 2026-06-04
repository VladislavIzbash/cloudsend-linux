use std::sync::OnceLock;
use std::time::Duration;

use cloudsend_client::CloudsendClient;
use cloudsend_client::auth::{TokenStore, Tokens};
use tokio::runtime::Runtime;
use tokio::time;

pub mod setup;

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().unwrap())
}

struct Da {
    tokens: Tokens,
}

impl TokenStore for Da {
    fn get_tokens(&self) -> &cloudsend_client::auth::Tokens {
        &self.tokens
    }

    fn update(&mut self, new_tokens: &cloudsend_client::auth::Tokens) -> eyre::Result<()> {
        self.tokens = new_tokens.clone();
        Ok(())
    }
}

pub fn do_initial_setup(
    sender: async_channel::Sender<eyre::Result<()>>,
    base_url: String,
    login: String,
    pasword: String,
) {
    runtime().spawn(async move {
        let res = _do_initial_setup(&base_url.to_string(), &login.to_string(), &pasword.to_string()).await;

        let _ = sender.send(res).await;
    });
}

async fn _do_initial_setup(base_url: &str, login: &str, pasword: &str) -> eyre::Result<()> {
    let da = Da {
        tokens: Tokens {
            access: String::new(),
            refresh: String::new(),
        },
    };
    let client = CloudsendClient::new(da, base_url);

    time::sleep(Duration::from_millis(2000)).await;

    dbg!("prelogin");
    // client.login(&login, &pasword).await?;
    dbg!("postlogin");

    Ok(())
}
