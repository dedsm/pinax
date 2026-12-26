use pinax_web::shared::ports::Secrets;

pub struct SystemSecrets;

impl Secrets for SystemSecrets {
    fn unguessable(&self) -> Result<[u8; 32], String> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|why| format!("the system gives no random value: {why}"))?;
        Ok(bytes)
    }
}
