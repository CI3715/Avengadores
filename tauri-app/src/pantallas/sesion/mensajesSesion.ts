// mensajesSesion.ts — Textos compartidos por las ventanas de sesión.

// Cuando el servidor está apagado o no hay internet: el mensaje de Rust más la tranquilidad de que lo personal sigue funcionando (RNF-17)
export function mensajeSinConexion(mensaje: string): string {
  return `${mensaje}. Tus cuentas, movimientos y tasas siguen funcionando sin conexión.`;
}
