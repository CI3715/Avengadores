export function validarContrasenaNueva(contrasena: string): string | undefined {
  const sinEspacios = contrasena.trim();
  if ([...sinEspacios].length < 12) return "Escribe al menos 12 caracteres.";
  if (contrasena !== sinEspacios) return "Quita los espacios al inicio y al final.";
}
