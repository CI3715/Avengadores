// HistorialTasaPantalla.tsx — Historial de una fuente para un par de monedas (ej. "BCV · USD → VES"), versión básica de RF-CAM-06:
// tasa vigente arriba y tabla con todas las tasas de esa fuente (Valor | Variación | Fecha | papelera), de la vigente a la más antigua.
// Las tasas de otras fuentes del mismo par no aparecen aquí: son tasas distintas y no se comparan.
// Cada tasa se puede eliminar (con confirmación); eliminarla no modifica ningún movimiento.
// El orden, el valor formateado y la variación los entrega el núcleo; aquí solo se filtran y se muestran.
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Icono from "../../componentes/comunes/Icono";
import FormularioTasa from "./FormularioTasa";
import InsigniaVariacion from "./InsigniaVariacion";
import ConfirmarEliminarTasa from "./ConfirmarEliminarTasa";
import { valorTasaParaMostrar } from "./valorTasa";
import { claveFuente, variacionEsDeLaMismaFuente } from "./gruposTasa";
import { useTasas } from "../../hooks/useTasas";
import { useMonedas } from "../../hooks/useMonedas";
import { formatearFecha } from "../../utilidades/fechas";
import type { TasaHistorialDto } from "../../tipos/tasa";
import "./tasas.css";

interface HistorialTasaPantallaProps {
  origen: string;       // moneda de origen del par, ej. "USD"
  destino: string;      // moneda de destino del par, ej. "VES"
  fuente: string;       // fuente elegida, ej. "BCV"
  onVolver: () => void; // regresa a "Monedas y tasas"
}

function HistorialTasaPantalla({ origen, destino, fuente, onVolver }: HistorialTasaPantallaProps) {
  // El núcleo filtra el par en los dos sentidos; aquí se dejan solo las de este sentido (USD → VES)
  const { tasas: tasasDelNucleo, cargando, error, recargar, registrarTasa, eliminarTasa } = useTasas(`${origen}/${destino}`);
  const { monedas } = useMonedas();
  const tasasDelPar = tasasDelNucleo.filter((t) => t.moneda_origen === origen && t.moneda_destino === destino);
  // Solo las de esta fuente ("BCV", "bcv" y " Bcv " cuentan como la misma)
  const tasas = tasasDelPar.filter((t) => claveFuente(t.fuente) === claveFuente(fuente));

  // true mientras está abierta la ventana "Registrar tasa de cambio"
  const [formularioAbierto, setFormularioAbierto] = useState(false);
  // Tasa que se pidió eliminar (null si la confirmación está cerrada)
  const [tasaAEliminar, setTasaAEliminar] = useState<TasaHistorialDto | null>(null);

  const monedaOrigen = monedas.find((m) => m.codigo === origen);
  const monedaDestino = monedas.find((m) => m.codigo === destino);
  const simboloDestino = monedaDestino?.simbolo ?? destino;

  // La primera tasa que entrega el núcleo es la vigente de esta fuente
  const vigente = tasas[0];

  return (
    <>
      <CabeceraPagina
        titulo={`${fuente} · ${origen} → ${destino}`}
        subtitulo={monedaOrigen && monedaDestino ? `${monedaOrigen.nombre} a ${monedaDestino.nombre}` : undefined}
      />

      <div className="page-contenido">
        {/* Barra: volver a la izquierda y "Registrar tasa" a la derecha */}
        <div className="detalle-barra">
          <button type="button" className="boton-volver" onClick={onVolver}>
            <Icono nombre="volver" />
            Volver a monedas y tasas
          </button>
          <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
            <Icono nombre="mas" tamano={16} />
            Registrar tasa
          </button>
        </div>

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {cargando && tasas.length === 0 && <p className="tasas-cargando">Cargando historial…</p>}

        {/* Tasa vigente en grande */}
        {vigente && (
          <section className="tarjeta tasa-vigente">
            <p className="tasa-vigente-etiqueta">Tasa vigente · {fuente}</p>
            <p className="tasa-vigente-valor monto">{valorTasaParaMostrar(vigente, simboloDestino)}</p>
            <p className="tasa-vigente-detalle">
              1 {origen} = {valorTasaParaMostrar(vigente, simboloDestino)} · {formatearFecha(vigente.fecha)}
              {variacionEsDeLaMismaFuente(vigente, tasasDelPar) && <InsigniaVariacion tasa={vigente} />}
            </p>
          </section>
        )}

        {/* Sin tasas de esta fuente (ej. se eliminó la última) */}
        {!cargando && tasas.length === 0 && !error && (
          <section className="tarjeta">
            <EstadoVacio
              titulo={`No hay tasas de ${fuente} para este par`}
              descripcion={`Registra cuánto vale 1 ${origen} en ${destino} según ${fuente}.`}
            />
          </section>
        )}

        {/* Historial: todas las tasas de esta fuente, de la vigente a la más antigua */}
        {tasas.length > 0 && (
          <section className="tarjeta tabla-tasas-tarjeta">
            <header className="historial-cabecera">
              <h2>Historial</h2>
              <span>
                {tasas.length} {tasas.length === 1 ? "tasa registrada" : "tasas registradas"}
              </span>
            </header>

            <div className="tabla-tasas-contenedor">
              <table className="tabla-tasas tabla-tasas--historial">
                <colgroup>
                  <col className="col-valor" />
                  <col className="col-variacion" />
                  <col className="col-fecha" />
                  <col className="col-accion" />
                </colgroup>
                <thead>
                  <tr>
                    <th>Valor</th>
                    <th>Variación</th>
                    <th>Fecha</th>
                    <th aria-label="Acciones" />
                  </tr>
                </thead>
                <tbody>
                  {tasas.map((tasa, indice) => (
                    <tr key={tasa.id}>
                      <td className="monto tabla-tasas-valor">
                        {valorTasaParaMostrar(tasa, simboloDestino)}
                      </td>

                      {/* Diferencia con la tasa anterior de esta fuente ("—" en la primera) */}
                      <td>
                        {variacionEsDeLaMismaFuente(tasa, tasasDelPar) ? (
                          <InsigniaVariacion tasa={tasa} />
                        ) : (
                          <span className="tabla-tasas-sin-dato">—</span>
                        )}
                      </td>

                      {/* Fecha y marcas: "Vigente" en la primera y "Primera tasa" en la más antigua */}
                      <td>
                        <span className="tabla-tasas-fecha">
                          {formatearFecha(tasa.fecha)}
                          {indice === 0 && <span className="insignia insignia--vigente">Vigente</span>}
                          {indice === tasas.length - 1 && tasas.length > 1 && (
                            <span className="insignia insignia--neutra">Primera tasa</span>
                          )}
                        </span>
                      </td>

                      <td>
                        <button
                          type="button"
                          className="boton-icono"
                          onClick={() => setTasaAEliminar(tasa)}
                          aria-label={`Eliminar la tasa del ${formatearFecha(tasa.fecha)}`}
                          title="Eliminar tasa"
                        >
                          <Icono nombre="papelera" />
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <p className="tabla-tasas-nota">Si hay más de una tasa para el mismo día, se usa la registrada más recientemente.</p>
          </section>
        )}
      </div>

      {/* Ventana "Registrar tasa de cambio" con el par y la fuente ya elegidos; al guardar, el hook recarga el historial */}
      {formularioAbierto && (
        <FormularioTasa
          origenInicial={origen}
          destinoInicial={destino}
          fuenteInicial={fuente}
          onRegistrar={registrarTasa}
          onCerrar={() => setFormularioAbierto(false)}
        />
      )}

      {/* Confirmación antes de eliminar una tasa */}
      {tasaAEliminar && (
        <ConfirmarEliminarTasa
          tasa={tasaAEliminar}
          simboloDestino={simboloDestino}
          onEliminar={eliminarTasa}
          onCerrar={() => setTasaAEliminar(null)}
        />
      )}
    </>
  );
}

export default HistorialTasaPantalla
