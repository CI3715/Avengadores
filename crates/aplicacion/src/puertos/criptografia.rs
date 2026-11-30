use crate::errores::ErrorAplicacion;

/// Puerto abstracto de criptografía para proteger respaldos y lotes personales (RF-INT-06, RNF-01).
pub trait CifradorRespaldo: Send + Sync {
    fn cifrar(&self, plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, ErrorAplicacion>;
    fn descifrar(
        &self,
        datos_cifrados: &[u8],
        passphrase: &str,
    ) -> Result<Vec<u8>, ErrorAplicacion>;
    fn esta_cifrado(&self, datos: &[u8]) -> bool;
}
