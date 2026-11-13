// InvitarAlGrupo.tsx — Ventana "Invitar a un amigo" del detalle de un grupo (RF-COM-02). Solo la ve el administrador.
// Ofrece los amigos que todavía no son miembros; el servidor revisa que sean amigos y que no tengan una invitación pendiente.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import type { AmigoDto } from "../../tipos/amistad";
import type { ErrorApp } from "../../tipos/errores";
import "../sesion/sesion.css";

const ID_FORMULARIO = "formulario-invitar-grupo";

interface InvitarAlGrupoProps {
  nombreGrupo: string;
  amigos: AmigoDto[]; // amigos que todavía no son miembros
  onInvitar: (usuarioId: string) => Promise<unknown>;
  onInvitado: (amigo: AmigoDto) => void;
  onCerrar: () => void;
}

function InvitarAlGrupo({ nombreGrupo, amigos, onInvitar, onInvitado, onCerrar }: InvitarAlGrupoProps) {
  const [elegido, setElegido] = useState(amigos[0]?.usuario_id ?? "");
  const [error, setError] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    const amigo = amigos.find((a) => a.usuario_id === elegido);
    if (!amigo) return;
    setError(null);
    setEnviando(true);
    try {
      await onInvitar(amigo.usuario_id);
      onInvitado(amigo);
      onCerrar();
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setEnviando(false);
    }
  }

  const pie =
    amigos.length > 0 ? (
      <>
        <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={enviando}>
          Cancelar
        </button>
        <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={enviando}>
          {enviando ? "Enviando…" : "Enviar invitación"}
          {!enviando && <Icono nombre="siguiente" tamano={16} />}
        </button>
      </>
    ) : undefined;

  return (
    <Modal
      clase="modal--sesion"
      etiqueta="Invitaciones"
      titulo="Invitar a un amigo"
      subtitulo={`Grupo: ${nombreGrupo}. Solo el administrador puede hacerlo.`}
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={enviando}
    >
      {amigos.length === 0 ? (
        <EstadoVacio
          titulo="No hay amigos disponibles"
          descripcion="Todas tus amistades ya son miembros o todavía no tienes amigos. Agrégalos desde la pantalla Amigos."
        />
      ) : (
        <form id={ID_FORMULARIO} className="formulario-sesion" onSubmit={enviar} noValidate>
          {error && <MensajeError mensaje={error} />}
          <CampoFormulario etiqueta="Amigo" htmlFor="invitar-amigo">
            <select id="invitar-amigo" value={elegido} onChange={(e) => setElegido(e.target.value)} disabled={enviando}>
              {amigos.map((amigo) => (
                <option key={amigo.usuario_id} value={amigo.usuario_id}>
                  {amigo.nombre_visible} (@{amigo.username})
                </option>
              ))}
            </select>
          </CampoFormulario>
          <p className="texto-ayuda-chico">No verá los gastos ni los balances hasta que acepte la invitación.</p>
        </form>
      )}
    </Modal>
  );
}

export default InvitarAlGrupo
