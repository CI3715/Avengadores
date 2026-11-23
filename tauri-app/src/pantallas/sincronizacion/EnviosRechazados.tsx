// EnviosRechazados.tsx — Tarjeta "Envíos rechazados" de la pantalla Sincronización (Entrega 7 §2.5).
// Gastos de grupo de la cola que el servidor no aceptó (por ejemplo, porcentajes que no suman 100 o ya no eres miembro).
// Salieron de la cola para no frenar a los siguientes. Cada uno dice "No se pudo enviar" y el motivo.
// "Descartar" pide confirmación y solo quita el registro de este dispositivo: no toca gastos aceptados ni tu libro.
// Solo se muestra si hay alguno.
import { useState } from "react";
import Icono from "../../componentes/comunes/Icono";
import Modal from "../../componentes/comunes/Modal";
import MensajeError from "../../componentes/comunes/MensajeError";
import { formatearFecha } from "../../utilidades/fechas";
import type { GastoEnColaDto } from "../../tipos/sincronizacion";
import type { ErrorApp } from "../../tipos/errores";

interface EnviosRechazadosProps {
  gastos: GastoEnColaDto[]; // solo los rechazados (estado "FALLIDO")
  onDescartar: (id: string) => Promise<void>;
  onDescartado: (gasto: GastoEnColaDto) => void;
}

function EnviosRechazados({ gastos, onDescartar, onDescartado }: EnviosRechazadosProps) {
  // Gasto que se pidió descartar (null si la confirmación está cerrada)
  const [aDescartar, setADescartar] = useState<GastoEnColaDto | null>(null);
  const [descartando, setDescartando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function confirmar() {
    if (!aDescartar) return;
    setDescartando(true);
    setError(null);
    try {
      await onDescartar(aDescartar.id);
      onDescartado(aDescartar);
      setADescartar(null);
    } catch (e) {
      setError((e as ErrorApp).mensaje);
    } finally {
      setDescartando(false);
    }
  }

  return (
    <section className="tarjeta tarjeta-amigos">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            Envíos rechazados <span className="contador">{gastos.length}</span>
          </h2>
          <p className="tarjeta-encabezado-subtitulo">Se retiraron de la cola para no detener los demás envíos.</p>
        </div>
        <span className="icono-suave icono-suave--error">
          <Icono nombre="alerta" />
        </span>
      </header>

      <ul className="lista-personas">
        {gastos.map((gasto) => (
          <li key={gasto.id} className="fila-bandeja">
            <span className="fila-bandeja-icono fila-bandeja-icono--error">
              <Icono nombre="alerta" tamano={18} />
            </span>
            <span className="fila-bandeja-datos">
              <strong>
                {gasto.nombre_grupo} · {gasto.concepto}
              </strong>
              <small>
                {formatearFecha(gasto.fecha)} · Motivo: {gasto.error_mensaje ?? "el servidor no aceptó el gasto."}
              </small>
            </span>
            <strong className="fila-bandeja-monto monto">
              {gasto.monto_formateado} {gasto.moneda}
            </strong>
            <span className="etiqueta-bandeja etiqueta-bandeja--rechazado">No se pudo enviar</span>
            <button
              type="button"
              className="boton boton--secundario boton-chico"
              onClick={() => {
                setError(null);
                setADescartar(gasto);
              }}
            >
              Descartar
            </button>
          </li>
        ))}
      </ul>

      {/* Confirmación antes de descartar */}
      {aDescartar && (
        <Modal
          titulo="Descartar envío rechazado"
          subtitulo={`${aDescartar.nombre_grupo} · ${aDescartar.concepto}`}
          onCerrar={() => setADescartar(null)}
          bloqueado={descartando}
          pie={
            <>
              <button
                type="button"
                className="boton boton--secundario"
                onClick={() => setADescartar(null)}
                disabled={descartando}
              >
                Cancelar
              </button>
              <button type="button" className="boton boton--peligro" onClick={confirmar} disabled={descartando}>
                {descartando ? "Descartando…" : "Descartar"}
              </button>
            </>
          }
        >
          {error && <MensajeError mensaje={error} />}
          <p className="texto-explicativo">
            Este gasto no se registró en el grupo. Al descartarlo solo se quita de esta lista: no cambia ningún gasto ya
            aceptado ni tus movimientos. Si lo necesitas, regístralo de nuevo desde el grupo.
          </p>
        </Modal>
      )}
    </section>
  );
}

export default EnviosRechazados
