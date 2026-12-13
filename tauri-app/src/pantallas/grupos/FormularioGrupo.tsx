// FormularioGrupo.tsx — Ventana "Crear un grupo" (RF-COM-01): nombre, actividad o fecha asociada, moneda del grupo,
// descripción opcional y, opcionalmente, los amigos a invitar (solo amigos confirmados, RF-COM-02).
// Las reglas (nombre obligatorio, moneda de 3 letras, invitar solo a amigos) las valida el servidor; aquí se muestra su error.
import { useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import { useMonedas } from "../../hooks/useMonedas";
import type { AmigoDto } from "../../tipos/amistad";
import type { CrearGrupoPayload } from "../../tipos/grupo";
import type { ErrorApp } from "../../tipos/errores";
import "../sesion/sesion.css";

type Campo = "nombre" | "moneda" | "actividad" | "descripcion";
const CAMPOS: Campo[] = ["nombre", "moneda", "actividad", "descripcion"];
const ID_FORMULARIO = "formulario-grupo";

interface FormularioGrupoProps {
  amigos: AmigoDto[];
  onCrear: (payload: CrearGrupoPayload, invitados: string[]) => Promise<unknown>;
  onCerrar: () => void;
}

function FormularioGrupo({ amigos, onCrear, onCerrar }: FormularioGrupoProps) {
  const { monedas, cargando: cargandoMonedas, error: errorMonedas, recargar: recargarMonedas } = useMonedas();
  // El grupo usa un código ISO de 3 letras (ej. USD); las monedas del catálogo con otro largo no se ofrecen.
  // El servidor vuelve a revisarlo.
  const monedasGrupo = monedas.filter((m) => m.codigo.length === 3);

  const [nombre, setNombre] = useState("");
  const [actividad, setActividad] = useState("");
  const [moneda, setMoneda] = useState("");
  const [descripcion, setDescripcion] = useState("");
  const [invitados, setInvitados] = useState<string[]>([]);
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Mientras no se elija, se propone USD si está en el catálogo
  const monedaElegida = monedasGrupo.find((m) => m.codigo === moneda)?.codigo
    ?? monedasGrupo.find((m) => m.codigo === "USD")?.codigo
    ?? monedasGrupo[0]?.codigo
    ?? "";
  const monedaDisponible = !cargandoMonedas && !errorMonedas && monedaElegida !== "";

  function alternarInvitado(usuarioId: string) {
    setInvitados((actuales) =>
      actuales.includes(usuarioId) ? actuales.filter((id) => id !== usuarioId) : [...actuales, usuarioId],
    );
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    if (guardando || !monedaDisponible) return;
    setErrores({});
    setErrorGeneral(null);
    setGuardando(true);
    try {
      await onCrear(
        {
          nombre: nombre.trim(),
          actividad: actividad.trim() || null,
          moneda: monedaElegida,
          descripcion: descripcion.trim() || null,
        },
        invitados,
      );
      onCerrar();
    } catch (e) {
      const error = e as ErrorApp;
      if (error.campo && (CAMPOS as string[]).includes(error.campo)) {
        setErrores({ [error.campo]: error.mensaje });
      } else {
        setErrorGeneral(error.mensaje);
      }
    } finally {
      setGuardando(false);
    }
  }

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={guardando || !monedaDisponible}>
        {guardando ? "Creando…" : "Crear grupo"}
        {!guardando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      clase="modal--sesion modal--ancho"
      etiqueta="Espacio compartido"
      titulo="Crear un grupo"
      subtitulo="Organiza un viaje, actividad o plan. Solo tus amigos pueden recibir invitaciones."
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      <form id={ID_FORMULARIO} className="formulario-sesion" onSubmit={enviar} noValidate>
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}

        <CampoFormulario etiqueta="Nombre" htmlFor="grupo-nombre" error={errores.nombre}>
          <input
            id="grupo-nombre"
            type="text"
            placeholder="Ej. Viaje a Mérida"
            value={nombre}
            onChange={(e) => setNombre(e.target.value)}
            disabled={guardando}
            autoFocus
          />
        </CampoFormulario>

        <CampoFormulario etiqueta="Actividad o fecha asociada" htmlFor="grupo-actividad" error={errores.actividad}>
          <input
            id="grupo-actividad"
            type="text"
            placeholder="Ej. Fin de semana en la playa"
            value={actividad}
            onChange={(e) => setActividad(e.target.value)}
            disabled={guardando}
          />
        </CampoFormulario>

        <div className="formulario-dos-columnas">
          <CampoFormulario etiqueta="Moneda del grupo" htmlFor="grupo-moneda" error={errores.moneda}>
            <select
              id="grupo-moneda"
              value={monedaElegida}
              onChange={(e) => setMoneda(e.target.value)}
              disabled={guardando || !monedaDisponible}
              aria-busy={cargandoMonedas}
            >
              {!monedaElegida && <option value="">{cargandoMonedas ? "Cargando monedas…" : "Sin monedas disponibles"}</option>}
              {monedasGrupo.map((m) => (
                <option key={m.codigo} value={m.codigo}>
                  {m.codigo} · {m.nombre}
                </option>
              ))}
            </select>
          </CampoFormulario>

          <CampoFormulario etiqueta="Descripción (opcional)" htmlFor="grupo-descripcion" error={errores.descripcion}>
            <input
              id="grupo-descripcion"
              type="text"
              placeholder="Un espacio para compartir"
              value={descripcion}
              onChange={(e) => setDescripcion(e.target.value)}
              disabled={guardando}
            />
          </CampoFormulario>
        </div>

        {errorMonedas && <MensajeError mensaje={errorMonedas.mensaje} onReintentar={recargarMonedas} />}

        {/* Amigos para invitar: casillas en dos columnas */}
        <div className="campo">
          <span className="campo-etiqueta">Invitar amigos (opcional)</span>
          {amigos.length === 0 ? (
            <p className="texto-ayuda-chico">Aún no tienes amigos para invitar. Puedes crear el grupo igualmente.</p>
          ) : (
            <div className="lista-casillas">
              {amigos.map((amigo) => (
                <label key={amigo.usuario_id} className="casilla">
                  <input
                    type="checkbox"
                    checked={invitados.includes(amigo.usuario_id)}
                    onChange={() => alternarInvitado(amigo.usuario_id)}
                    disabled={guardando}
                  />
                  <span>
                    {amigo.nombre_visible}
                    <small>@{amigo.username}</small>
                  </span>
                </label>
              ))}
            </div>
          )}
        </div>

        <p className="texto-ayuda-chico">Los invitados no podrán ver gastos ni balances hasta aceptar.</p>
      </form>
    </Modal>
  );
}

export default FormularioGrupo
