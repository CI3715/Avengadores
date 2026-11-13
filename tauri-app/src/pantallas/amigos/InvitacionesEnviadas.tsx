// InvitacionesEnviadas.tsx — Tarjeta "Invitaciones enviadas": personas a las que invitaste y todavía no responden.
import Avatar from "../../componentes/comunes/Avatar";
import type { InvitacionAmistadDto } from "../../tipos/amistad";

interface InvitacionesEnviadasProps {
  invitaciones: InvitacionAmistadDto[];
}

function InvitacionesEnviadas({ invitaciones }: InvitacionesEnviadasProps) {
  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">Invitaciones enviadas</h2>
          <p className="tarjeta-encabezado-subtitulo">Esperando una respuesta</p>
        </div>
      </header>

      {invitaciones.length === 0 ? (
        <p className="texto-tranquilo">No tienes invitaciones pendientes.</p>
      ) : (
        <ul className="lista-personas">
          {invitaciones.map((invitacion) => (
            <li key={invitacion.amistad_id} className="persona-fila">
              <Avatar nombre={invitacion.nombre_visible} />
              <span className="persona-datos">
                <strong>{invitacion.nombre_visible}</strong>
                <small>@{invitacion.username}</small>
              </span>
              <span className="etiqueta-pendiente">Pendiente</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export default InvitacionesEnviadas
