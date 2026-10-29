// HistorialTasaPantalla.tsx — Historial de un par de monedas (ej. USD → VES), versión básica de RF-CAM-06:
// tasa vigente arriba y lista de todas las tasas del par con fuente, fecha y valor, de la vigente a la más antigua.
// Cada tasa se puede eliminar (con confirmación); eliminarla no modifica ningún movimiento.
// El orden y cuál es la vigente los decide el núcleo; aquí solo se marca la primera como "Vigente" y la última como "Primera tasa".
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Modal from "../../componentes/comunes/Modal";
import Icono from "../../componentes/comunes/Icono";
import FormularioTasa from "./FormularioTasa";
import InsigniaVariacion from "./InsigniaVariacion";
import { valorTasaParaMostrar } from "./valorTasa";
import { useTasas } from "../../hooks/useTasas";
import { useMonedas } from "../../hooks/useMonedas";
import { formatearDecimal } from "../../utilidades/formatoDecimal";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import type { ErrorApp } from "../../tipos/errores";
import "./tasas.css";

interface HistorialTasaPantallaProps {
  origen: string;       // moneda de origen del par, ej. "USD"
  destino: string;      // moneda de destino del par, ej. "VES"
  onVolver: () => void; // regresa a "Tasas de cambio"
}

function HistorialTasaPantalla({ origen, destino, onVolver }: HistorialTasaPantallaProps) {
  // El núcleo filtra el par en los dos sentidos; aquí se dejan solo las de este sentido (USD → VES)
  const { tasas: tasasDelPar, cargando, error, recargar, registrarTasa, eliminarTasa } = useTasas(`${origen}/${destino}`);
  const { monedas } = useMonedas();
  const tasas = tasasDelPar.filter((t) => t.moneda_origen === origen && t.moneda_destino === destino);

  // true mientras está abierta la ventana "Nueva tasa"
  const [formularioAbierto, setFormularioAbierto] = useState(false);
  // Tasa que se pidió eliminar (null si la confirmación está cerrada)
  const [tasaAEliminar, setTasaAEliminar] = useState<TasaHistorialDto | null>(null);
  const [eliminando, setEliminando] = useState(false);
  const [errorEliminar, setErrorEliminar] = useState<string | null>(null);

  const monedaOrigen = monedas.find((m) => m.codigo === origen);
  const monedaDestino = monedas.find((m) => m.codigo === destino);
  const simboloDestino = monedaDestino?.simbolo ?? destino;

  // La primera tasa que entrega el núcleo es la vigente
  const vigente = tasas[0];

  // Elimina la tasa confirmada; si el núcleo lo rechaza, el mensaje se muestra en la misma ventana
  async function confirmarEliminacion() {
    if (!tasaAEliminar) return;
    setEliminando(true);
    setErrorEliminar(null);
    try {
      await eliminarTasa(tasaAEliminar.id);
      setTasaAEliminar(null);
    } catch (e) {
      setErrorEliminar((e as ErrorApp).mensaje);
    } finally {
      setEliminando(false);
    }
  }

  // Cierra la confirmación sin eliminar nada
  function cancelarEliminacion() {
    setTasaAEliminar(null);
    setErrorEliminar(null);
  }

  return (
    <>
      <CabeceraPagina
        titulo={`${origen} → ${destino}`}
        subtitulo={monedaOrigen && monedaDestino ? `${monedaOrigen.nombre} a ${monedaDestino.nombre}` : undefined}
      />

      <div className="page-contenido">
        {/* Barra: volver a la izquierda y "Nueva tasa" a la derecha */}
        <div className="detalle-barra">
          <button type="button" className="boton-volver" onClick={onVolver}>
            <Icono nombre="volver" />
            Volver a tasas
          </button>
          <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
            <Icono nombre="mas" />
            Nueva tasa
          </button>
        </div>

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {cargando && tasas.length === 0 && <p className="tasas-cargando">Cargando historial…</p>}

        {/* Tasa vigente en grande */}
        {vigente && (
          <section className="tarjeta tasa-vigente">
            <p className="tasa-vigente-etiqueta">Tasa vigente</p>
            <p className="tasa-vigente-valor monto">{valorTasaParaMostrar(vigente, simboloDestino)}</p>
            <p className="tasa-vigente-equivalencia">
              1 {origen} = {formatearDecimal(vigente.valor)} {destino}
            </p>
            <p className="tasa-vigente-detalle">
              {vigente.fuente} · {formatearFecha(vigente.fecha)}
              <InsigniaVariacion tasa={vigente} />
            </p>
          </section>
        )}

        {/* Historial: todas las tasas del par, de la vigente a la más antigua */}
        {!cargando && tasas.length === 0 && !error && (
          <section className="tarjeta">
            <EstadoVacio
              titulo="No hay tasas registradas para este par"
              descripcion={`Registra cuánto vale 1 ${origen} en ${destino} para poder usarla en tu patrimonio.`}
            />
          </section>
        )}

        {tasas.length > 0 && (
          <section className="tarjeta historial-tasas">
            <header className="historial-tasas-cabecera">
              <h2>Historial</h2>
              <span>
                {tasas.length} {tasas.length === 1 ? "tasa registrada" : "tasas registradas"}
              </span>
            </header>

            <ul className="historial-tasas-lista">
              {tasas.map((tasa, indice) => (
                <li key={tasa.id} className="historial-tasa">
                  <div className="historial-tasa-datos">
                    <p className="historial-tasa-fuente">{tasa.fuente}</p>
                    <p className="historial-tasa-fecha">{formatearFecha(tasa.fecha)}</p>
                  </div>

                  {/* Marcas: "Vigente" en la primera, variación si llega y "Primera tasa" en la más antigua */}
                  <div className="historial-tasa-marcas">
                    {indice === 0 && <span className="insignia insignia--vigente">Vigente</span>}
                    <InsigniaVariacion tasa={tasa} />
                    {indice === tasas.length - 1 && tasas.length > 1 && (
                      <span className="insignia insignia--neutra">Primera tasa</span>
                    )}
                  </div>

                  <span className="historial-tasa-valor monto">{valorTasaParaMostrar(tasa, simboloDestino)}</span>

                  <button
                    type="button"
                    className="boton-icono"
                    onClick={() => setTasaAEliminar(tasa)}
                    aria-label={`Eliminar la tasa de ${tasa.fuente} del ${formatearFecha(tasa.fecha)}`}
                    title="Eliminar tasa"
                  >
                    <Icono nombre="papelera" />
                  </button>
                </li>
              ))}
            </ul>

            <p className="historial-tasas-nota">Si hay más de una tasa para el mismo día, se usa la registrada más recientemente.</p>
          </section>
        )}
      </div>

      {/* Ventana "Nueva tasa" con el par ya elegido; al guardar, el hook recarga el historial */}
      {formularioAbierto && (
        <FormularioTasa
          origenInicial={origen}
          destinoInicial={destino}
          onRegistrar={registrarTasa}
          onCerrar={() => setFormularioAbierto(false)}
        />
      )}

      {/* Confirmación antes de eliminar una tasa */}
      {tasaAEliminar && (
        <Modal
          titulo="¿Eliminar esta tasa?"
          subtitulo={`${valorTasaParaMostrar(tasaAEliminar, simboloDestino)} · ${tasaAEliminar.fuente} · ${formatearFecha(tasaAEliminar.fecha)}`}
          onCerrar={cancelarEliminacion}
          bloqueado={eliminando}
          pie={
            <>
              <button type="button" className="boton boton--secundario" onClick={cancelarEliminacion} disabled={eliminando}>
                Cancelar
              </button>
              <button type="button" className="boton boton--peligro" onClick={confirmarEliminacion} disabled={eliminando}>
                {eliminando ? "Eliminando…" : "Eliminar tasa"}
              </button>
            </>
          }
        >
          {errorEliminar && <MensajeError mensaje={errorEliminar} />}
          <p className="texto-explicativo">
            No se modifica ningún movimiento ni saldo: los movimientos nunca guardan una conversión.
            Si era la tasa vigente, se usará la anterior del mismo par.
          </p>
        </Modal>
      )}
    </>
  );
}

export default HistorialTasaPantalla
