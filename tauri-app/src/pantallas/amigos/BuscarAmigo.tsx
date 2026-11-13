// BuscarAmigo.tsx — Tarjeta "Encontrar un amigo" (RF-SOC-04): búsqueda por nombre de usuario EXACTO, sin búsqueda parcial ni listados.
// El resultado muestra nombre visible y @usuario (nunca el correo) y, a la derecha, "Eres tú", "Amigo", "Pendiente",
// "Te invitó" o el botón "Invitar". Esas marcas solo comparan con el listado que ya envió el servidor;
// las reglas (no invitarse a uno mismo, no duplicar invitaciones) las vuelve a revisar el servidor (RF-SOC-05).
import { useState, type FormEvent } from "react";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import type { ListadoAmistadesDto, UsuarioPublicoDto } from "../../tipos/amistad";
import type { ErrorApp } from "../../tipos/errores";

interface BuscarAmigoProps {
  miUsuario: string;                                         // @usuario con sesión, para marcar "Eres tú"
  listado: ListadoAmistadesDto | null;                       // amigos e invitaciones, para marcar el resultado
  onBuscar: (usuario: string) => Promise<UsuarioPublicoDto>;
  onInvitar: (usuarioId: string) => Promise<unknown>;
  onAviso: (texto: string) => void;                          // mensaje verde arriba de la pantalla
}

function BuscarAmigo({ miUsuario, listado, onBuscar, onInvitar, onAviso }: BuscarAmigoProps) {
  const [texto, setTexto] = useState("");
  const [resultado, setResultado] = useState<UsuarioPublicoDto | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [invitando, setInvitando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function buscar(evento: FormEvent) {
    evento.preventDefault();
    const usuario = texto.trim();
    if (usuario === "") return;
    setBuscando(true);
    setError(null);
    setResultado(null);
    try {
      setResultado(await onBuscar(usuario));
    } catch (e) {
      const errorApp = e as ErrorApp;
      setError(
        errorApp.campo === "no_encontrado"
          ? `${errorApp.mensaje}. Revisa que el nombre de usuario esté escrito exactamente igual.`
          : errorApp.mensaje,
      );
    } finally {
      setBuscando(false);
    }
  }

  async function invitar(usuario: UsuarioPublicoDto) {
    setInvitando(true);
    setError(null);
    try {
      await onInvitar(usuario.id);
      onAviso(`Invitación enviada a @${usuario.username}. La amistad se activa cuando la acepte.`);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setInvitando(false);
    }
  }

  // Qué se muestra a la derecha del resultado
  function marcaDe(usuario: UsuarioPublicoDto) {
    if (usuario.username === miUsuario) return <span className="etiqueta-amigos">Eres tú</span>;
    if (listado?.amigos.some((a) => a.usuario_id === usuario.id)) {
      return (
        <span className="amigo-confirmado">
          <Icono nombre="check" tamano={14} />
          Amigo
        </span>
      );
    }
    if (listado?.invitaciones_enviadas.some((i) => i.usuario_id === usuario.id)) {
      return <span className="etiqueta-pendiente">Pendiente</span>;
    }
    if (listado?.invitaciones_recibidas.some((i) => i.usuario_id === usuario.id)) {
      return <span className="etiqueta-pendiente">Te invitó</span>;
    }
    return (
      <button type="button" className="boton boton--primario boton-chico" onClick={() => invitar(usuario)} disabled={invitando}>
        <Icono nombre="mas" tamano={14} />
        {invitando ? "Invitando…" : "Invitar"}
      </button>
    );
  }

  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Encontrar un amigo</h2>
          <p className="tarjeta-encabezado-subtitulo">
            Búsqueda exacta por nombre de usuario, sin mostrar correos electrónicos.
          </p>
        </div>
        <span className="icono-suave">
          <Icono nombre="buscar" tamano={18} />
        </span>
      </header>

      {/* Lupa, campo y botón "Buscar" en una sola barra */}
      <form className="buscador-amigos" onSubmit={buscar}>
        <Icono nombre="buscar" tamano={18} />
        <input
          type="text"
          placeholder="Ej. diego"
          aria-label="Nombre de usuario exacto"
          value={texto}
          onChange={(e) => {
            setTexto(e.target.value);
            setError(null);
          }}
          disabled={buscando}
        />
        <button type="submit" className="boton boton--primario" disabled={buscando || texto.trim() === ""}>
          {buscando ? "Buscando…" : "Buscar"}
        </button>
      </form>

      {error && (
        <p className="amigos-error" role="alert">
          {error}
        </p>
      )}

      {/* Persona encontrada */}
      {resultado && (
        <div className="resultado-busqueda">
          <Avatar nombre={resultado.nombre_visible} />
          <span className="persona-datos">
            <strong>{resultado.nombre_visible}</strong>
            <small>@{resultado.username}</small>
          </span>
          {marcaDe(resultado)}
        </div>
      )}
    </section>
  );
}

export default BuscarAmigo
