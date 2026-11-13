// InvitacionesRecibidas.tsx — Tarjeta "Invitaciones recibidas": cada persona que quiere agregarte, con "Aceptar" y "Rechazar".
// Solo el destinatario responde y una invitación respondida no se vuelve a responder (RF-SOC-05); eso lo controla el servidor.
import { useState } from "react";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import type { InvitacionAmistadDto } from "../../tipos/amistad";
import type { ErrorApp } from "../../tipos/errores";

interface InvitacionesRecibidasProps {
  invitaciones: InvitacionAmistadDto[];
  onResponder: (amistadId: string, aceptar: boolean) => Promise<unknown>;
  onAviso: (texto: string) => void;
}

function InvitacionesRecibidas({ invitaciones, onResponder, onAviso }: InvitacionesRecibidasProps) {
  // Invitación que se está respondiendo (para desactivar sus botones)
  const [respondiendo, setRespondiendo] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function responder(invitacion: InvitacionAmistadDto, aceptar: boolean) {
    setRespondiendo(invitacion.amistad_id);
    setError(null);
    try {
      await onResponder(invitacion.amistad_id, aceptar);
      onAviso(aceptar ? `Ahora tú y @${invitacion.username} son amigos.` : "Invitación rechazada.");
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setRespondiendo(null);
    }
  }

  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Invitaciones recibidas</h2>
          <p className="tarjeta-encabezado-subtitulo">Tu decisión es necesaria</p>
        </div>
        {invitaciones.length > 0 && <span className="contador-circulo">{invitaciones.length}</span>}
      </header>

      {error && (
        <p className="amigos-error" role="alert">
          {error}
        </p>
      )}

      {invitaciones.length === 0 ? (
        <p className="texto-tranquilo">No tienes invitaciones por responder.</p>
      ) : (
        <ul className="lista-personas">
          {invitaciones.map((invitacion) => (
            <li key={invitacion.amistad_id} className="invitacion">
              <div className="invitacion-persona">
                <Avatar nombre={invitacion.nombre_visible} />
                <span className="persona-datos">
                  <strong>{invitacion.nombre_visible}</strong>
                  <small>@{invitacion.username} quiere agregarte</small>
                </span>
              </div>
              <div className="invitacion-acciones">
                <button
                  type="button"
                  className="boton boton--primario boton-chico"
                  onClick={() => responder(invitacion, true)}
                  disabled={respondiendo !== null}
                >
                  <Icono nombre="check" tamano={14} />
                  Aceptar
                </button>
                <button
                  type="button"
                  className="boton boton--secundario boton-chico"
                  onClick={() => responder(invitacion, false)}
                  disabled={respondiendo !== null}
                >
                  Rechazar
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export default InvitacionesRecibidas
