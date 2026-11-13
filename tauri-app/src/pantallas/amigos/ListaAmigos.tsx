// ListaAmigos.tsx — Tarjeta "Mis amistades": solo las personas que aceptaron la invitación (INV-10), con la opción de eliminar.
// Eliminar pide confirmación y avisa que los grupos y gastos que ya comparten se conservan (RF-SOC-06).
import { useState } from "react";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Modal from "../../componentes/comunes/Modal";
import MensajeError from "../../componentes/comunes/MensajeError";
import type { AmigoDto } from "../../tipos/amistad";
import type { ErrorApp } from "../../tipos/errores";

interface ListaAmigosProps {
  amigos: AmigoDto[];
  onEliminar: (amistadId: string) => Promise<unknown>;
  onAviso: (texto: string) => void;
}

function ListaAmigos({ amigos, onEliminar, onAviso }: ListaAmigosProps) {
  // Amigo que se pidió eliminar (null si la confirmación está cerrada)
  const [aEliminar, setAEliminar] = useState<AmigoDto | null>(null);
  const [eliminando, setEliminando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function confirmar() {
    if (!aEliminar) return;
    setEliminando(true);
    setError(null);
    try {
      await onEliminar(aEliminar.amistad_id);
      onAviso(`Amistad con @${aEliminar.username} eliminada. Los grupos y gastos que comparten se conservan.`);
      setAEliminar(null);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setEliminando(false);
    }
  }

  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            Mis amistades <span className="contador">{amigos.length}</span>
          </h2>
          <p className="tarjeta-encabezado-subtitulo">Solo son amigos quienes aceptaron su invitación.</p>
        </div>
      </header>

      {amigos.length === 0 ? (
        <EstadoVacio titulo="Todavía no hay amistades" descripcion="Busca un usuario por su nombre exacto para invitarlo." />
      ) : (
        <ul className="lista-personas">
          {amigos.map((amigo) => (
            <li key={amigo.amistad_id} className="persona-fila">
              <Avatar nombre={amigo.nombre_visible} />
              <span className="persona-datos">
                <strong>{amigo.nombre_visible}</strong>
                <small>@{amigo.username}</small>
              </span>
              <span className="amigo-confirmado">
                <Icono nombre="check" tamano={14} />
                Amigo
              </span>
              <button
                type="button"
                className="boton-icono boton-icono--borde"
                onClick={() => {
                  setError(null);
                  setAEliminar(amigo);
                }}
                aria-label={`Eliminar amistad con @${amigo.username}`}
                title="Eliminar amistad"
              >
                <Icono nombre="papelera" tamano={16} />
              </button>
            </li>
          ))}
        </ul>
      )}

      {/* Confirmación antes de eliminar */}
      {aEliminar && (
        <Modal
          titulo="Eliminar amistad"
          subtitulo={`${aEliminar.nombre_visible} · @${aEliminar.username}`}
          onCerrar={() => setAEliminar(null)}
          bloqueado={eliminando}
          pie={
            <>
              <button type="button" className="boton boton--secundario" onClick={() => setAEliminar(null)} disabled={eliminando}>
                Cancelar
              </button>
              <button type="button" className="boton boton--peligro" onClick={confirmar} disabled={eliminando}>
                {eliminando ? "Eliminando…" : "Eliminar amistad"}
              </button>
            </>
          }
        >
          {error && <MensajeError mensaje={error} />}
          <p className="texto-explicativo">
            ¿Eliminar tu amistad con @{aEliminar.username}? Ya no podrán invitarse a grupos nuevos, pero los grupos y gastos que
            ya comparten se conservarán sin cambios.
          </p>
        </Modal>
      )}
    </section>
  );
}

export default ListaAmigos
