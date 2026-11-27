// Valida la forma de la dirección y evita enviar credenciales dentro de la URL.
export function esUrlGitValida(direccion: string): boolean {
  if (/\s/.test(direccion)) return false;
  // Sintaxis SSH de Git, por ejemplo git@servidor:equipo/libro.git.
  if (/^[\w.-]+@[\w.-]+:[^?#]+$/.test(direccion)) return true;

  if (!/^(https?:\/\/|ssh:\/\/)/i.test(direccion)) return false;

  try {
    const url = new URL(direccion);
    const esWeb = url.protocol === "https:" || url.protocol === "http:";
    return (esWeb || url.protocol === "ssh:") && Boolean(url.hostname) &&
      url.pathname.length > 1 && !url.password && !url.search && !url.hash &&
      (!esWeb || !url.username);
  } catch {
    return false;
  }
}
