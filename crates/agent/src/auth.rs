//! Onde Code's sign-in: the shared "Sign in with Onde" provider from `ed-acp`.
//!
//! The browser flow writes the same `env` file `--setup` does, so a key from the browser, from
//! `--setup` or from `ONDE_API_KEY` all reach the model the same way. Next to it, `session.json`
//! keeps the signed-in user for later.

use ed_acp::OndeSignIn;

use crate::profile::INFO;

/// The id of the auth method, as the client sends it in `authenticate`.
pub use ed_acp::ONDE_SIGN_IN_METHOD_ID as METHOD_ID;

/// The sign-in the profile offers, with the icon on the page the browser lands on.
pub fn sign_in() -> OndeSignIn {
    OndeSignIn::new(INFO).logo_png(include_bytes!("../assets/sign-in-logo.png"))
}

/// `onde-code --login`: the browser sign-in from a terminal. The URL is printed as well as
/// opened, for ssh and headless boxes where the browser is somewhere else.
pub async fn login_from_terminal() -> anyhow::Result<()> {
    sign_in().login_in_terminal().await
}

#[cfg(test)]
mod tests {
    use agent_client_protocol::schema::v1::AuthMethod;
    use ed_acp::AuthProvider;

    use super::*;

    #[test]
    fn the_method_is_an_agent_method_named_onde() {
        let method = sign_in().method();
        assert!(matches!(method, AuthMethod::Agent(_)));
        assert_eq!(&*method.id().0, METHOD_ID);
        assert_eq!(METHOD_ID, "onde");
    }
}
